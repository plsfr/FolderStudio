use crate::Result;
use std::{
    fs,
    io::{Error, Write},
    os::windows::{ffi::OsStrExt, fs::OpenOptionsExt, io::AsRawHandle},
    path::{Component, Path, PathBuf, Prefix},
    ptr::null_mut,
    sync::atomic::{AtomicU64, Ordering},
};
use windows_sys::Win32::{Storage::FileSystem::*, System::Registry::*, UI::Shell::*};

fn wide(s: impl AsRef<std::ffi::OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain(Some(0)).collect()
}
fn error() -> String {
    Error::last_os_error().to_string()
}
pub fn attrs(path: &Path) -> Result<u32> {
    let a = unsafe { GetFileAttributesW(wide(path).as_ptr()) };
    if a == INVALID_FILE_ATTRIBUTES {
        return Err(error());
    }
    if a & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err("Links and junctions are blocked".into());
    }
    Ok(a)
}
pub fn set_attrs(path: &Path, flags: u32) -> Result<()> {
    let mut flags = flags
        & (FILE_ATTRIBUTE_SYSTEM
            | FILE_ATTRIBUTE_READONLY
            | FILE_ATTRIBUTE_HIDDEN
            | FILE_ATTRIBUTE_ARCHIVE
            | FILE_ATTRIBUTE_NOT_CONTENT_INDEXED);
    if flags == 0 {
        flags = FILE_ATTRIBUTE_NORMAL;
    }
    if unsafe { SetFileAttributesW(wide(path).as_ptr(), flags) } == 0 {
        return Err(error());
    }
    Ok(())
}
pub fn identity(path: &Path) -> Result<String> {
    let f = fs::OpenOptions::new()
        .read(true)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
        .map_err(|e| e.to_string())?;
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    if unsafe { GetFileInformationByHandle(f.as_raw_handle(), &mut info) } == 0 {
        return Err(error());
    }
    if info.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0
        || info.nNumberOfLinks > 1 && info.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY == 0
    {
        return Err("Linked files are blocked".into());
    }
    Ok(format!(
        "{:08x}{:08x}{:08x}{:08x}{:08x}",
        info.dwVolumeSerialNumber,
        info.nFileIndexHigh,
        info.nFileIndexLow,
        info.ftCreationTime.dwHighDateTime,
        info.ftCreationTime.dwLowDateTime
    ))
}
pub fn canonical(input: &str, folder: bool) -> Result<PathBuf> {
    let path = Path::new(input);
    if input.contains(['\0', '\r', '\n'])
        || input.len() > 32760
        || !path.is_absolute()
        || !matches!(path.components().next(),Some(Component::Prefix(p)) if matches!(p.kind(),Prefix::Disk(_)|Prefix::VerbatimDisk(_)))
        || path.components().any(|c| {
            matches!(c, Component::ParentDir)
                || matches!(c,Component::Normal(v) if v.to_string_lossy().contains(':'))
        })
    {
        return Err("Choose an absolute local path".into());
    }
    let root = path.ancestors().last().unwrap();
    if unsafe { GetDriveTypeW(wide(root).as_ptr()) } != 3 {
        return Err("Only local fixed drives are supported".into());
    }
    for ancestor in path.ancestors().filter(|a| a.parent().is_some()) {
        attrs(ancestor)?;
    }
    let canonical = fs::canonicalize(path).map_err(|e| e.to_string())?;
    if canonical.is_dir() != folder || !folder && !canonical.is_file() {
        return Err("Wrong file type".into());
    }
    Ok(canonical)
}
pub fn display(p: &Path) -> String {
    p.to_string_lossy().trim_start_matches(r"\\?\").into()
}
pub fn target(input: &str, home: &Path) -> Result<PathBuf> {
    let path = canonical(input, true)?;
    let normal = display(&path).to_lowercase();
    let user = std::env::var("USERPROFILE")
        .unwrap_or_default()
        .to_lowercase();
    let temp = std::env::temp_dir().to_string_lossy().to_lowercase();
    let temporary = normal.starts_with(&(temp.trim_end_matches('\\').to_string() + "\\"));
    let protected = [
        "SystemRoot",
        "ProgramFiles",
        "ProgramFiles(x86)",
        "ProgramData",
        "LOCALAPPDATA",
        "APPDATA",
    ]
    .iter()
    .filter_map(|k| std::env::var(k).ok())
    .map(|s| s.to_lowercase())
    .any(|p| normal == p || normal.starts_with(&(p + "\\")));
    if path.parent().is_none()
        || normal == user
        || normal == temp
        || normal.starts_with(&display(home).to_lowercase())
        || (!temporary
            && (protected
                || normal.split('\\').any(|n| {
                    matches!(
                        n,
                        "windows"
                            | "program files"
                            | "program files (x86)"
                            | "programdata"
                            | "appdata"
                            | "$recycle.bin"
                            | "system volume information"
                    )
                })))
        || normal.ends_with("\\users")
        || attrs(&path)? & FILE_ATTRIBUTE_SYSTEM != 0
    {
        return Err("Protected folder. Select a personal subfolder.".into());
    }
    Ok(path)
}
pub fn atomic(path: &Path, bytes: &[u8], replace: bool) -> Result<()> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let temp = path.with_file_name(format!(
        ".folderstudio-{}-{}.tmp",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let mut file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&temp)
        .map_err(|e| e.to_string())?;
    let result = file.write_all(bytes).and_then(|_| file.sync_all());
    drop(file);
    let result = result.and_then(|_| {
        let flags = MOVEFILE_WRITE_THROUGH
            | if replace {
                MOVEFILE_REPLACE_EXISTING
            } else {
                0
            };
        if unsafe { MoveFileExW(wide(&temp).as_ptr(), wide(path).as_ptr(), flags) } == 0 {
            Err(Error::last_os_error())
        } else {
            Ok(())
        }
    });
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result.map_err(|e| e.to_string())
}
/// Windows caches per-folder settings separately from the contents of desktop.ini.
/// Explicitly publish the icon through the Shell's folder customization API.
pub fn publish_icon(folder: &Path, icon: &str) -> Result<()> {
    let path = wide(display(folder));
    let mut icon = wide(icon);
    if path.len() > 260 || icon.len() > 260 {
        return Ok(());
    }
    let mut settings = SHFOLDERCUSTOMSETTINGS {
        dwSize: std::mem::size_of::<SHFOLDERCUSTOMSETTINGS>() as u32,
        dwMask: FCSM_ICONFILE,
        pszIconFile: icon.as_mut_ptr(),
        cchIconFile: icon.len() as u32,
        iIconIndex: 0,
        ..Default::default()
    };
    let hr = unsafe { SHGetSetFolderCustomSettings(&mut settings, path.as_ptr(), FCS_FORCEWRITE) };
    if hr < 0 {
        return Err(format!("Windows Shell: 0x{:08X}", hr as u32));
    }
    Ok(())
}
pub fn refresh(folder: &Path) {
    for (p, event) in [
        (folder, SHCNE_UPDATEITEM),
        (folder.parent().unwrap(), SHCNE_UPDATEDIR),
    ] {
        let path = wide(display(p));
        unsafe {
            SHChangeNotify(
                event as i32,
                SHCNF_PATHW | SHCNF_FLUSH,
                path.as_ptr().cast(),
                std::ptr::null(),
            )
        }
    }
}
const KEY: &str = r"Software\Classes\Directory\shell\FolderStudio";
fn reg_set(key: &str, name: &str, value: &str) -> Result<()> {
    let mut h = null_mut();
    let code = unsafe { RegCreateKeyW(HKEY_CURRENT_USER, wide(key).as_ptr(), &mut h) };
    if code != 0 {
        return Err(Error::from_raw_os_error(code as i32).to_string());
    }
    let data = wide(value);
    let code = unsafe {
        RegSetValueExW(
            h,
            wide(name).as_ptr(),
            0,
            REG_SZ,
            data.as_ptr().cast(),
            (data.len() * 2) as u32,
        )
    };
    unsafe {
        RegCloseKey(h);
    }
    if code != 0 {
        return Err(Error::from_raw_os_error(code as i32).to_string());
    }
    Ok(())
}
pub fn menu(enabled: Option<bool>) -> Result<bool> {
    let key = wide(KEY);
    let mut len = 0;
    let exists = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            wide(format!("{KEY}\\command")).as_ptr(),
            std::ptr::null(),
            RRF_RT_REG_SZ,
            null_mut(),
            null_mut(),
            &mut len,
        )
    } == 0;
    let Some(enable) = enabled else {
        return Ok(exists);
    };
    if enable {
        let exe = std::env::current_exe()
            .map_err(|e| e.to_string())?
            .display()
            .to_string();
        reg_set(KEY, "", "Open with Folder Studio")?;
        reg_set(KEY, "Icon", &exe)?;
        reg_set(&format!("{KEY}\\command"), "", &format!("\"{exe}\" \"%1\""))?;
    } else {
        let code = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, key.as_ptr()) };
        if code != 0 && code != 2 {
            return Err(Error::from_raw_os_error(code as i32).to_string());
        }
    }
    unsafe {
        SHChangeNotify(
            SHCNE_ASSOCCHANGED as i32,
            SHCNF_IDLIST,
            std::ptr::null(),
            std::ptr::null(),
        )
    }
    Ok(enable)
}
