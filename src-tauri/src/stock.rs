use crate::Result;
use resvg::tiny_skia::{IntSize, Pixmap};
use std::{mem::size_of, ptr::null_mut, sync::OnceLock};
use windows_sys::Win32::{Foundation::*, System::LibraryLoader::*, UI::Shell::*};

struct Module(HMODULE);
impl Drop for Module {
    fn drop(&mut self) {
        unsafe {
            FreeLibrary(self.0);
        }
    }
}
impl Module {
    fn resource(&self, id: u16, kind: u16) -> Result<&[u8]> {
        unsafe {
            let r = FindResourceW(self.0, id as usize as _, kind as usize as _);
            if r.is_null() {
                return Err("Missing Windows icon resource".into());
            }
            let h = LoadResource(self.0, r);
            if h.is_null() {
                return Err("Cannot load icon resource".into());
            }
            let data = LockResource(h);
            let len = SizeofResource(self.0, r) as usize;
            if data.is_null() || len > 16 * 1024 * 1024 {
                return Err("Invalid resource".into());
            }
            Ok(std::slice::from_raw_parts(data.cast(), len))
        }
    }
}
fn extract() -> Result<Vec<Pixmap>> {
    let mut info = SHSTOCKICONINFO::default();
    info.cbSize = size_of::<SHSTOCKICONINFO>() as u32;
    if unsafe { SHGetStockIconInfo(SIID_FOLDER, SHGSI_ICONLOCATION, &mut info) } < 0
        || info.iIcon >= 0
    {
        return Err("Windows folder resource unavailable".into());
    }
    let h = unsafe {
        LoadLibraryExW(
            info.szPath.as_ptr(),
            null_mut(),
            LOAD_LIBRARY_AS_DATAFILE | LOAD_LIBRARY_AS_IMAGE_RESOURCE,
        )
    };
    if h.is_null() {
        return Err("Cannot read Windows folder resource".into());
    }
    let module = Module(h);
    let group = module.resource(info.iIcon.unsigned_abs() as u16, 14)?;
    let mut frames = Vec::new();
    for entry in group
        .get(6..)
        .ok_or("Invalid folder resource")?
        .chunks_exact(14)
    {
        let data = module.resource(u16::from_le_bytes([entry[12], entry[13]]), 3)?;
        let mut ico = vec![0, 0, 1, 0, 1, 0];
        ico.extend_from_slice(&entry[..12]);
        ico.extend_from_slice(&22u32.to_le_bytes());
        ico.extend_from_slice(data);
        let Ok(img) = image::load_from_memory_with_format(&ico, image::ImageFormat::Ico) else {
            continue;
        };
        let (w, h) = (img.width(), img.height());
        if w != h || w > 256 {
            continue;
        }
        let mut raw = img.into_rgba8().into_raw();
        for p in raw.chunks_exact_mut(4) {
            for i in 0..3 {
                p[i] = ((p[i] as u16 * p[3] as u16 + 127) / 255) as u8;
            }
        }
        if let Some(frame) = Pixmap::from_vec(raw, IntSize::from_wh(w, h).unwrap()) {
            frames.push(frame)
        }
    }
    if frames.is_empty() {
        return Err("No usable Windows frames".into());
    }
    Ok(frames)
}
fn frames() -> &'static [Pixmap] {
    static DATA: OnceLock<Vec<Pixmap>> = OnceLock::new();
    DATA.get_or_init(|| extract().unwrap_or_default())
}
pub fn available() -> bool {
    !frames().is_empty()
}
pub fn folder(n: u32, color: [u8; 3]) -> Result<Pixmap> {
    let frame = frames()
        .iter()
        .min_by_key(|p| {
            if p.width() >= n {
                p.width() - n
            } else {
                n - p.width() + 512
            }
        })
        .ok_or("Select Classic in Settings")?;
    let mut out = frame.clone();
    if color == [255, 216, 106] {
        return Ok(out);
    }
    for p in out.data_mut().chunks_exact_mut(4) {
        if p[3] == 0 {
            continue;
        }
        let a = p[3] as f32;
        let r = p[0] as f32 / a;
        let g = p[1] as f32 / a;
        let b = p[2] as f32 / a;
        let light = ((b - 0.416) * 0.7 + (g - 0.847) * 0.55).clamp(-0.65, 0.75);
        let shade = (1. - r) * 1.6;
        for i in 0..3 {
            let base = color[i] as f32 / 255.;
            let v = if light > 0. {
                base + (1. - base) * light
            } else {
                base * (1. + light)
            };
            p[i] = (a * (v * (1. - shade)).clamp(0., 1.)).round() as u8;
        }
    }
    Ok(out)
}
#[test]
fn stock_frames() {
    let sizes = frames().iter().map(|p| p.width()).collect::<Vec<_>>();
    println!("Windows sizes: {sizes:?}");
    assert!(sizes.contains(&256));
    assert_ne!(
        folder(32, [255, 216, 106]).unwrap(),
        folder(32, [0, 100, 200]).unwrap()
    );
}
