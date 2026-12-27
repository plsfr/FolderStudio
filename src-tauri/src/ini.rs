use crate::Result;
use windows_sys::Win32::Globalization::{MultiByteToWideChar, CP_ACP, MB_ERR_INVALID_CHARS};
fn decode(bytes: &[u8]) -> Result<String> {
    if bytes.starts_with(&[255, 254]) || bytes.starts_with(&[254, 255]) {
        if bytes.len() % 2 != 0 {
            return Err("Invalid UTF-16 desktop.ini".into());
        }
        let chars = bytes[2..]
            .chunks_exact(2)
            .map(|p| {
                if bytes[0] == 255 {
                    u16::from_le_bytes([p[0], p[1]])
                } else {
                    u16::from_be_bytes([p[0], p[1]])
                }
            })
            .collect::<Vec<_>>();
        return String::from_utf16(&chars).map_err(|e| e.to_string());
    }
    let raw = bytes.strip_prefix(&[239, 187, 191]).unwrap_or(bytes);
    if let Ok(text) = std::str::from_utf8(raw) {
        return Ok(text.into());
    }
    if raw.len() != bytes.len() {
        return Err("Invalid UTF-8 desktop.ini".into());
    }
    let mut buf = vec![0u16; raw.len()];
    let len = unsafe {
        MultiByteToWideChar(
            CP_ACP,
            MB_ERR_INVALID_CHARS,
            raw.as_ptr(),
            raw.len() as i32,
            buf.as_mut_ptr(),
            buf.len() as i32,
        )
    };
    if len == 0 {
        return Err("Unknown desktop.ini encoding".into());
    }
    String::from_utf16(&buf[..len as usize]).map_err(|e| e.to_string())
}
pub fn update(bytes: &[u8], icon: &str) -> Result<Vec<u8>> {
    let txt = decode(bytes)?;
    if txt.contains('\0') || icon.contains(['\n', '\r', '\0']) {
        return Err("Invalid desktop.ini or icon path".into());
    }
    let mut lines = Vec::new();
    let mut section = false;
    let mut found = false;
    for raw in txt.lines() {
        let line = raw.trim();
        if line.starts_with('[') {
            if section {
                lines.push(format!("IconResource={icon},0"));
            }
            section = line.eq_ignore_ascii_case("[.ShellClassInfo]");
            if section && found {
                return Err("Multiple ShellClassInfo sections".into());
            }
            found |= section;
        }
        if section
            && line.split_once('=').is_some_and(|(key, _)| {
                ["IconResource", "IconFile", "IconIndex"]
                    .iter()
                    .any(|k| key.trim().eq_ignore_ascii_case(k))
            })
        {
            continue;
        }
        lines.push(raw.to_string());
    }
    if !found {
        lines.push("[.ShellClassInfo]".into())
    }
    if !found || section {
        lines.push(format!("IconResource={icon},0"));
    }
    let content = lines.join("\r\n") + "\r\n";
    Ok([255u8, 254]
        .into_iter()
        .chain(content.encode_utf16().flat_map(u16::to_le_bytes))
        .collect())
}
#[test]
fn keep_other_settings() {
    let original="; Test\r\n[.shellclassinfo]\r\nInfoTip=Привет\r\nIconFile=abc\r\nIconIndex=1\r\n[Other]\r\nIconResource=keep\r\n";
    let out = update(original.as_bytes(), "D:\\Тест\\one.ico").unwrap();
    let s = decode(&out).unwrap();
    assert!(s.contains(
        "InfoTip=Привет\r\nIconResource=D:\\Тест\\one.ico,0\r\n[Other]\r\nIconResource=keep"
    ));
    assert!(!s.contains("IconFile"));
    assert_eq!(update(&out, "D:\\Тест\\one.ico").unwrap(), out);
    assert!(update(&[0, 1], "a").is_err());
}
