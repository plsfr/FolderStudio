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

pub struct Handle(pub windows_sys::Win32::Foundation::HANDLE);
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            windows_sys::Win32::Foundation::CloseHandle(self.0);
        }
    }
}
fn process_token() -> Result<Handle> {
    use windows_sys::Win32::{Security::TOKEN_QUERY, System::Threading::*};
    let mut token = null_mut();
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) } == 0 {
        return Err(error());
    }
    Ok(Handle(token))
}
pub fn elevated() -> Result<bool> {
    use windows_sys::Win32::Security::*;
    let token = process_token()?;
    let mut value = TOKEN_ELEVATION::default();
    let mut size = 0;
    if unsafe {
        GetTokenInformation(
            token.0,
            TokenElevation,
            (&mut value as *mut TOKEN_ELEVATION).cast(),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut size,
        )
    } == 0
    {
        return Err(error());
    }
    Ok(value.TokenIsElevated != 0)
}
pub fn user_sid() -> Result<Vec<u8>> {
    use windows_sys::Win32::Security::*;
    let token = process_token()?;
    let mut size = 0;
    unsafe {
        GetTokenInformation(token.0, TokenUser, null_mut(), 0, &mut size);
    }
    if size == 0 || size > 65536 {
        return Err("Cannot read the Windows account identity".into());
    }
    let mut buffer = vec![0usize; (size as usize).div_ceil(std::mem::size_of::<usize>())];
    if unsafe {
        GetTokenInformation(
            token.0,
            TokenUser,
            buffer.as_mut_ptr().cast(),
            size,
            &mut size,
        )
    } == 0
    {
        return Err(error());
    }
    let user = unsafe { &*buffer.as_ptr().cast::<TOKEN_USER>() };
    if unsafe { IsValidSid(user.User.Sid) } == 0 {
        return Err("Invalid Windows account identity".into());
    }
    let len = unsafe { GetLengthSid(user.User.Sid) };
    Ok(unsafe { std::slice::from_raw_parts(user.User.Sid.cast::<u8>(), len as usize) }.to_vec())
}
pub fn permission_error(message: &str) -> bool {
    message.contains("os error 5")
        || message.contains("os error 1314")
        || message.contains("0x80070005")
}
/// Ask the filesystem for the access this operation will need; do not change ACLs.
pub fn needs_elevation(folder: &Path) -> bool {
    let open = |path: &Path, access| {
        fs::OpenOptions::new()
            .access_mode(access)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
            .open(path)
    };
    if let Err(e) = open(folder, FILE_ADD_FILE | FILE_WRITE_ATTRIBUTES) {
        return matches!(e.raw_os_error(), Some(5 | 1314));
    }
    let ini = folder.join("desktop.ini");
    if ini.exists() {
        if let Err(e) = open(&ini, FILE_WRITE_DATA | FILE_WRITE_ATTRIBUTES | DELETE) {
            return matches!(e.raw_os_error(), Some(5 | 1314));
        }
    }
    false
}
pub fn operation_lock(home: &Path) -> Result<fs::File> {
    fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .share_mode(0)
        .open(home.join("folders.lock"))
        .map_err(|e| {
            if matches!(e.raw_os_error(), Some(32 | 33)) {
                "Another operation is running".into()
            } else {
                e.to_string()
            }
        })
}

pub(crate) fn wide(s: impl AsRef<std::ffi::OsStr>) -> Vec<u16> {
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
    let data = display(home).to_lowercase();
    if path.parent().is_none() {
        return Err("Select a folder, not a drive root".into());
    }
    if normal == data || normal.starts_with(&(data + "\\")) {
        return Err("Folder Studio's data directory cannot be customized".into());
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
        if replace && path.exists() {
            // ReplaceFile merges the original file's DACL and filesystem
            // metadata instead of inheriting the temporary file's permissions.
            return if unsafe {
                ReplaceFileW(
                    wide(path).as_ptr(),
                    wide(&temp).as_ptr(),
                    std::ptr::null(),
                    0,
                    std::ptr::null(),
                    std::ptr::null(),
                )
            } == 0
            {
                Err(Error::last_os_error())
            } else {
                Ok(())
            };
        }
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
    let ini = folder.join("desktop.ini");
    let folder_attributes = attrs(folder)?;
    let attributes = attrs(&ini)?;
    if attributes & FILE_ATTRIBUTE_READONLY != 0 {
        set_attrs(&ini, attributes & !FILE_ATTRIBUTE_READONLY)?;
    }
    let hr = unsafe { SHGetSetFolderCustomSettings(&mut settings, path.as_ptr(), FCS_FORCEWRITE) };
    let restored = set_attrs(&ini, attributes);
    let restored_folder = set_attrs(folder, folder_attributes);
    if hr < 0 {
        return Err(format!("Windows Shell: 0x{:08X}", hr as u32));
    }
    restored?;
    restored_folder?;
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
