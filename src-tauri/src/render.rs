use crate::{Result, Store};
use base64::{engine::general_purpose::STANDARD, Engine};
use image::{GenericImageView, ImageFormat, ImageReader};
use resvg::{
    tiny_skia::{FilterQuality, Pixmap, PixmapPaint, Transform},
    usvg,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::HashMap, io::Cursor, sync::OnceLock};

pub const SIZES: [u32; 10] = [16, 20, 24, 32, 40, 48, 64, 96, 128, 256];
pub fn hash(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}
pub fn url(data: &[u8]) -> String {
    format!("data:image/png;base64,{}", STANDARD.encode(data))
}
pub fn decode(s: &str) -> Result<Vec<u8>> {
    if s.len() > 24_000_000 {
        return Err("Image too large".into());
    }
    STANDARD.decode(s).map_err(|e| e.to_string())
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Style {
    pub template: String,
    pub color: String,
    pub symbol: String,
    pub contrast: i16,
    pub tint: Option<String>,
    pub size: u16,
    pub x: i16,
    pub y: i16,
    pub opacity: u16,
    pub whole: bool,
    pub original: bool,
}
fn rgb(s: &str) -> Result<[u8; 3]> {
    if s.len() != 7 || !s.starts_with('#') || !s[1..].bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Expected #RRGGBB".into());
    }
    let n = u32::from_str_radix(&s[1..], 16).unwrap();
    Ok([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}
fn shade(c: [u8; 3], k: f32) -> String {
    let f =
        |v: u8| (v as f32 + (if k < 0. { v as f32 } else { 255. - v as f32 }) * k).round() as u8;
    format!("#{:02x}{:02x}{:02x}", f(c[0]), f(c[1]), f(c[2]))
}
type Glyph = (String, u32, u32, String, String, String);
fn catalog() -> &'static HashMap<String, (u32, u32, String)> {
    static DATA: OnceLock<HashMap<String, (u32, u32, String)>> = OnceLock::new();
    DATA.get_or_init(|| {
        serde_json::from_str::<Vec<Glyph>>(include_str!("../../catalog.json"))
            .unwrap()
            .into_iter()
            .map(|(id, w, h, d, _, _)| (id, (w, h, d)))
            .collect()
    })
}
pub fn custom(id: &str) -> bool {
    id.len() == 65 && id.starts_with('@') && id[1..].bytes().all(|b| b.is_ascii_hexdigit())
}
const FOLDER_CENTER_Y: f32 = 137.;
impl Style {
    pub fn migrate_position(&mut self) {
        if !self.whole && (-100..=100).contains(&self.y) {
            self.y += 16;
        }
    }
    pub fn validate(&self) -> Result<()> {
        rgb(&self.color)?;
        if let Some(t) = &self.tint {
            rgb(t)?;
        }
        if !matches!(self.template.as_str(), "classic" | "windows")
            || !(-100..=100).contains(&self.contrast)
            || self.opacity > 100
            || !(10..=150).contains(&self.size)
            || !(-100..=100).contains(&self.x)
            || !(-100..=116).contains(&self.y)
            || (self.whole && !custom(&self.symbol))
            || (!self.symbol.is_empty()
                && !custom(&self.symbol)
                && !catalog().contains_key(&self.symbol))
        {
            return Err("Invalid appearance or unavailable symbol".into());
        }
        Ok(())
    }
}
fn tree(svg: &str) -> Result<usvg::Tree> {
    let mut opt = usvg::Options::default();
    opt.image_href_resolver = usvg::ImageHrefResolver {
        resolve_data: Box::new(|_, _, _| None),
        resolve_string: Box::new(|_, _| None),
    };
    usvg::Tree::from_str(svg, &opt).map_err(|e| e.to_string())
}
fn safe_svg(data: &[u8]) -> Result<usvg::Tree> {
    let xml = std::str::from_utf8(data).map_err(|e| e.to_string())?;
    let doc = roxmltree::Document::parse_with_options(
        xml,
        roxmltree::ParsingOptions {
            nodes_limit: 8000,
            ..Default::default()
        },
    )
    .map_err(|e| e.to_string())?;
    if doc.root_element().tag_name().name() != "svg" || xml.contains("<?xml-stylesheet") {
        return Err("Invalid SVG".into());
    }
    for node in doc.descendants().filter(|n| n.is_element()) {
        if !matches!(
            node.tag_name().name(),
            "svg"
                | "g"
                | "path"
                | "rect"
                | "circle"
                | "ellipse"
                | "line"
                | "polygon"
                | "polyline"
                | "defs"
                | "linearGradient"
                | "radialGradient"
                | "stop"
                | "clipPath"
                | "title"
                | "desc"
                | "use"
        ) {
            return Err("Only static SVG shapes and gradients are supported".into());
        }
        for a in node.attributes() {
            let val = a.value().to_ascii_lowercase();
            if a.name().starts_with("on")
                || a.name() == "style"
                || a.name() == "href" && !val.starts_with('#')
                || val.contains("url(") && !val.starts_with("url(#")
                || val.contains("javascript:")
            {
                return Err("External resources and scripts are prohibited".into());
            }
        }
    }
    let svg = tree(xml)?;
    if svg.root().children().is_empty() {
        return Err("Empty SVG".into());
    }
    Ok(svg)
}
enum Image {
    Vector(usvg::Tree),
    Raster(Pixmap),
}
impl Image {
    fn parse(data: &[u8]) -> Result<Self> {
        if data.is_empty() || data.len() > 16 * 1024 * 1024 {
            return Err("Image must be under 16 MB".into());
        }
        let Ok(format) = image::guess_format(data) else {
            return Ok(Self::Vector(safe_svg(data)?));
        };
        if !matches!(
            format,
            ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP | ImageFormat::Ico
        ) {
            return Err("Unsupported image".into());
        }
        let mut reader = ImageReader::with_format(Cursor::new(data), format);
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(4096);
        limits.max_image_height = Some(4096);
        limits.max_alloc = Some(96 * 1024 * 1024);
        reader.limits(limits);
        let img = reader.decode().map_err(|e| e.to_string())?;
        let (w, h) = img.dimensions();
        let mut pixels = img.into_rgba8().into_raw();
        for p in pixels.chunks_exact_mut(4) {
            for i in 0..3 {
                p[i] = ((p[i] as u16 * p[3] as u16 + 127) / 255) as u8
            }
        }
        Ok(Self::Raster(
            Pixmap::from_vec(
                pixels,
                resvg::tiny_skia::IntSize::from_wh(w, h).ok_or("Invalid dimensions")?,
            )
            .ok_or("Invalid pixels")?,
        ))
    }
}
pub fn save_image(store: &Store, data: &[u8]) -> Result<String> {
    Image::parse(data)?;
    let id = hash(data);
    store.asset("cache", &id, data)?;
    Ok(format!("@{id}"))
}
pub struct Renderer {
    base: Option<usvg::Tree>,
    img: Option<Image>,
    style: Style,
}
impl Renderer {
    pub fn new(store: &Store, s: Style) -> Result<Self> {
        s.validate()?;
        let c = rgb(&s.color)?;
        let ink = s
            .tint
            .clone()
            .unwrap_or_else(|| shade(c, s.contrast as f32 / 100.));
        let mut symbol = String::new();
        let mut img = None;
        if custom(&s.symbol) {
            img = Some(Image::parse(&store.image(&s.symbol)?)?);
        } else if !s.symbol.is_empty() {
            let (w, h, d) = &catalog()[&s.symbol];
            let scale = 1.1 * s.size as f32 / (*w).max(*h) as f32;
            let x = 128. + s.x as f32 - *w as f32 * scale / 2.;
            let y = FOLDER_CENTER_Y + s.y as f32 - *h as f32 * scale / 2.;
            symbol = format!(
                r#"<path transform="translate({x} {y}) scale({scale})" fill="{ink}" opacity="{}" d="{d}"/>"#,
                s.opacity as f32 / 100.
            );
        }
        let base = if s.whole {
            None
        } else if s.template == "windows" {
            Some(tree(&format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="256" height="256">{symbol}</svg>"#
            ))?)
        } else {
            let mut svg = include_str!("../../assets/folder.svg").to_string();
            for (key, k) in [
                ("@top", 0.04),
                ("@dark", -0.34),
                ("@edge", -0.24),
                ("@light", 0.21),
                ("@base", 0.),
                ("@bottom", -0.12),
            ] {
                svg = svg.replace(key, &shade(c, k))
            }
            Some(tree(&svg.replace("@symbol", &symbol))?)
        };
        Ok(Self {
            base,
            img,
            style: s,
        })
    }
    pub fn png(&self, n: u32) -> Result<Vec<u8>> {
        if !(16..=512).contains(&n) {
            return Err("Invalid preview size".into());
        }
        let factor = if n <= 64 { 4 } else { 2 };
        let side = n * factor;
        let mut canvas = Pixmap::new(side, side).unwrap();
        let scale = side as f32 / 256.;
        if let Some(folder) = &self.base {
            if self.style.template == "windows" {
                let frame = crate::stock::folder(n, rgb(&self.style.color)?)?;
                let ratio = side as f32 / frame.width() as f32;
                canvas.draw_pixmap(
                    0,
                    0,
                    frame.as_ref(),
                    &PixmapPaint {
                        quality: FilterQuality::Bicubic,
                        ..Default::default()
                    },
                    Transform::from_scale(ratio, ratio),
                    None,
                );
            }
            resvg::render(
                folder,
                Transform::from_scale(scale, scale),
                &mut canvas.as_mut(),
            );
        }
        if let Some(img) = &self.img {
            let s = &self.style;
            let (w, h) = match img {
                Image::Vector(t) => (t.size().width(), t.size().height()),
                Image::Raster(p) => (p.width() as f32, p.height() as f32),
            };
            let k = scale * s.size as f32 * (if s.whole { 2.56 } else { 1.1 }) / w.max(h);
            let x = scale * (128. + s.x as f32) - w * k / 2.;
            let y =
                scale * ((if s.whole { 128. } else { FOLDER_CENTER_Y }) + s.y as f32) - h * k / 2.;
            let tr = Transform::from_row(k, 0., 0., k, x, y);
            let mut layer = Pixmap::new(side, side).unwrap();
            match img {
                Image::Vector(t) => resvg::render(t, tr, &mut layer.as_mut()),
                Image::Raster(p) => layer.draw_pixmap(
                    0,
                    0,
                    p.as_ref(),
                    &PixmapPaint {
                        quality: FilterQuality::Bicubic,
                        ..Default::default()
                    },
                    tr,
                    None,
                ),
            }
            if !s.original {
                let ink = s
                    .tint
                    .clone()
                    .unwrap_or_else(|| shade(rgb(&s.color).unwrap(), s.contrast as f32 / 100.));
                let c = rgb(&ink)?;
                for p in layer.data_mut().chunks_exact_mut(4) {
                    for i in 0..3 {
                        p[i] = ((c[i] as u16 * p[3] as u16 + 127) / 255) as u8
                    }
                }
            }
            canvas.draw_pixmap(
                0,
                0,
                layer.as_ref(),
                &PixmapPaint {
                    opacity: s.opacity as f32 / 100.,
                    ..Default::default()
                },
                Transform::identity(),
                None,
            );
        }
        let mut result = Pixmap::new(n, n).unwrap();
        let samples = factor * factor;
        for y in 0..n {
            for x in 0..n {
                let mut sum = [0u32; 4];
                for dy in 0..factor {
                    for dx in 0..factor {
                        let index = (((y * factor + dy) * side + x * factor + dx) * 4) as usize;
                        for (i, c) in sum.iter_mut().enumerate() {
                            *c += canvas.data()[index + i] as u32;
                        }
                    }
                }
                let off = ((y * n + x) * 4) as usize;
                for (i, c) in sum.iter().enumerate() {
                    result.data_mut()[off + i] = ((c + samples / 2) / samples) as u8;
                }
            }
        }
        result.encode_png().map_err(|e| e.to_string())
    }
    pub fn ico(&self) -> Result<Vec<u8>> {
        let mut bytes = vec![0, 0, 1, 0, SIZES.len() as u8, 0];
        let mut data = Vec::new();
        for n in SIZES {
            let png = self.png(n)?;
            bytes.extend_from_slice(&[n as u8, n as u8, 0, 0, 1, 0, 32, 0]);
            bytes.extend_from_slice(&(png.len() as u32).to_le_bytes());
            bytes.extend_from_slice(
                &(6 + 16 * SIZES.len() as u32 + data.len() as u32).to_le_bytes(),
            );
            data.extend(png);
        }
        bytes.extend(data);
        Ok(bytes)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn svg_security() {
        for content in [
            "<script/>",
            "<image href='file:///abc'/>",
            "<path onclick='x'/>",
            "<use href='http://abc'/>",
        ] {
            assert!(safe_svg(format!("<svg xmlns='http://www.w3.org/2000/svg' width='12' height='12'>{content}</svg>").as_bytes()).is_err())
        }
    }
    #[test]
    fn color() {
        assert_eq!(shade([128, 0, 255], -0.5), "#400080");
        assert_eq!(shade([128, 0, 255], 1.), "#ffffff");
        assert!(rgb("#abcdef00").is_err())
    }
}
