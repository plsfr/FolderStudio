use crate::{
    render,
    store::{self, Action, Report, Store},
    win, Result,
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{Read, Write},
    os::windows::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    sync::atomic::Ordering,
};
use windows_sys::Win32::{
    Foundation::*,
    Storage::FileSystem::*,
    System::Threading::*,
    UI::{Shell::*, WindowsAndMessaging::SW_HIDE},
};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    owner: Vec<u8>,
    paths: Vec<String>,
    action: Action,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Reply {
    outcome: Result<Vec<Report>>,
}

fn validate_request(request: &Request) -> Result<()> {
    if request.owner != win::user_sid()? {
        return Err("The administrator must use the same Windows account".into());
    }
    if request.paths.is_empty() || request.paths.len() > 10000 {
        return Err("Select 1–10,000 folders".into());
    }
    if let Action::Apply(style) = &request.action {
        style.validate()?;
    }
    if request
        .paths
        .iter()
        .any(|path| path.len() > 32760 || path.contains(['\0', '\n', '\r']))
    {
        return Err("Invalid folder path".into());
    }
    Ok(())
}

fn job_path(home: &Path, token: &str) -> Result<PathBuf> {
    if token.len() != 32 || !token.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err("Invalid operation identifier".into());
    }
    Ok(home.join("operations").join(token))
}
fn new_token() -> Result<String> {
    let mut id: windows_sys::core::GUID = unsafe { std::mem::zeroed() };
    if unsafe { windows_sys::Win32::System::Com::CoCreateGuid(&mut id) } < 0 {
        return Err("Cannot create an operation identifier".into());
    }
    Ok(format!(
        "{:08x}{:04x}{:04x}{}",
        id.data1,
        id.data2,
        id.data3,
        id.data4
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    ))
}
fn pin_directories(home: &Path, job: &Path) -> Result<Vec<fs::File>> {
    [
        home,
        job.parent().ok_or("Invalid operation directory")?,
        job,
    ]
    .iter()
    .map(|path| {
        win::canonical(&path.to_string_lossy(), true)?;
        fs::OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
            .open(path)
            .map_err(|e| e.to_string())
    })
    .collect()
}
fn cleanup(job: &Path) {
    // Delete only the files this operation created, never a recursive tree.
    for name in ["request.json", "progress.jsonl", "reply.json", "cancel"] {
        let _ = fs::remove_file(job.join(name));
    }
    let _ = fs::remove_dir(job);
}

/// Separate entry point, reached before Tauri and its single-instance hook.
pub fn worker(token: &str, digest: &str) -> Result<()> {
    if !win::elevated()? {
        return Err("Administrator access is required".into());
    }
    let store = Store::local()?;
    execute_request(&store, token, digest)
}
fn execute_request(store: &Store, token: &str, digest: &str) -> Result<()> {
    if digest.len() != 64 || !digest.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err("Invalid operation checksum".into());
    }
    let job = job_path(&store.home, token)?;
    let _directories = pin_directories(&store.home, &job)?;
    let data = store::read(&job.join("request.json"), 4 * 1024 * 1024)?;
    if render::hash(&data) != digest {
        return Err("The operation request changed".into());
    }
    let request: Request = serde_json::from_slice(&data).map_err(|e| e.to_string())?;
    validate_request(&request)?;
    let mut progress = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(job.join("progress.jsonl"))
        .map_err(|e| e.to_string())?;
    let outcome = store.batch(request.paths, request.action, |report| {
        if let Ok(mut line) = serde_json::to_vec(report) {
            line.push(b'\n');
            let _ = progress.write_all(&line);
        }
        if job.join("cancel").exists() {
            store.cancel.store(true, Ordering::Release);
        }
    });
    win::atomic(
        &job.join("reply.json"),
        &store::json(&Reply { outcome })?,
        false,
    )
}

fn deliver_progress(job: &Path, delivered: &mut usize, progress: &mut impl FnMut(&Report)) {
    let mut data = String::new();
    if let Ok(file) = fs::File::open(job.join("progress.jsonl")) {
        let _ = file.take(32 * 1024 * 1024).read_to_string(&mut data);
    }
    // A final incomplete line is retried at the next poll.
    let reports = data
        .lines()
        .filter_map(|line| serde_json::from_str::<Report>(line).ok())
        .collect::<Vec<_>>();
    for report in reports.iter().skip(*delivered) {
        progress(report);
    }
    *delivered = reports.len();
}

fn administrator_batch(
    store: &Store,
    paths: Vec<String>,
    action: Action,
    progress: &mut impl FnMut(&Report),
) -> Result<Vec<Report>> {
    let request = Request {
        owner: win::user_sid()?,
        paths,
        action,
    };
    validate_request(&request)?;
    fs::create_dir_all(store.home.join("operations")).map_err(|e| e.to_string())?;
    let token = new_token()?;
    let job = job_path(&store.home, &token)?;
    fs::create_dir(&job).map_err(|e| e.to_string())?;
    let directories = pin_directories(&store.home, &job)?;
    let result = (|| {
        let data = store::json(&request)?;
        win::atomic(&job.join("request.json"), &data, false)?;
        let exe = win::wide(std::env::current_exe().map_err(|e| e.to_string())?);
        let verb = win::wide("runas");
        let args = win::wide(format!(
            "--folder-operation {token} {}",
            render::hash(&data)
        ));
        use windows_sys::Win32::System::Com::*;
        let initialized = unsafe {
            CoInitializeEx(
                std::ptr::null(),
                (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32,
            )
        };
        if initialized < 0 && initialized != RPC_E_CHANGED_MODE {
            return Err(format!(
                "Cannot initialize Windows Shell: 0x{:08X}",
                initialized as u32
            ));
        }
        struct Apartment(bool);
        impl Drop for Apartment {
            fn drop(&mut self) {
                if self.0 {
                    unsafe {
                        CoUninitialize();
                    }
                }
            }
        }
        let _apartment = Apartment(initialized >= 0);
        let mut launch = SHELLEXECUTEINFOW {
            cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
            lpVerb: verb.as_ptr(),
            lpFile: exe.as_ptr(),
            lpParameters: args.as_ptr(),
            nShow: SW_HIDE,
            ..Default::default()
        };
        if unsafe { ShellExecuteExW(&mut launch) } == 0 {
            let error = std::io::Error::last_os_error();
            return Err(if error.raw_os_error() == Some(1223) {
                "Administrator request was cancelled".into()
            } else {
                error.to_string()
            });
        }
        if launch.hProcess.is_null() {
            return Err("Cannot monitor the administrator operation".into());
        }
        let process = win::Handle(launch.hProcess);
        let mut delivered = 0;
        loop {
            let state = unsafe { WaitForSingleObject(process.0, 100) };
            deliver_progress(&job, &mut delivered, progress);
            if store.cancel.load(Ordering::Acquire) && !job.join("cancel").exists() {
                let _ = fs::OpenOptions::new()
                    .create_new(true)
                    .write(true)
                    .open(job.join("cancel"));
            }
            if state == WAIT_OBJECT_0 {
                break;
            }
            if state == WAIT_FAILED {
                return Err(std::io::Error::last_os_error().to_string());
            }
        }
        deliver_progress(&job, &mut delivered, progress);
        let mut code = 0;
        if unsafe { GetExitCodeProcess(process.0, &mut code) } == 0 {
            return Err(std::io::Error::last_os_error().to_string());
        }
        if code != 0 || !job.join("reply.json").exists() {
            return Err("Administrator operation could not finish. Run Folder Studio as administrator with the same Windows account.".into());
        }
        let reply: Reply =
            serde_json::from_slice(&store::read(&job.join("reply.json"), 32 * 1024 * 1024)?)
                .map_err(|e| e.to_string())?;
        store.reload()?;
        reply.outcome
    })();
    drop(directories);
    cleanup(&job);
    result
}

pub fn batch(
    store: &Store,
    paths: Vec<String>,
    action: Action,
    mut progress: impl FnMut(&Report),
    elevation: impl FnOnce(),
) -> Result<Vec<Report>> {
    let _busy = store.begin()?;
    let elevated = win::elevated()?;
    if !elevated
        && (store.pending_needs_elevation()
            || paths
                .iter()
                .any(|path| win::needs_elevation(Path::new(path))))
    {
        elevation();
        return administrator_batch(store, paths, action, &mut progress);
    }
    let result = store.batch_inner(paths.clone(), action.clone(), |report| {
        if elevated
            || !report
                .error
                .as_ref()
                .is_some_and(|e| win::permission_error(e))
        {
            progress(report);
        }
    });
    match result {
        Err(error) if !elevated && win::permission_error(&error) => {
            elevation();
            administrator_batch(store, paths, action, &mut progress)
        }
        Ok(mut reports) if !elevated => {
            let retry = reports
                .iter()
                .filter(|r| r.error.as_ref().is_some_and(|e| win::permission_error(e)))
                .map(|r| r.path.clone())
                .collect::<Vec<_>>();
            if retry.is_empty() || store.cancel.load(Ordering::Acquire) {
                return Ok(reports);
            }
            elevation();
            match administrator_batch(store, retry, action, &mut progress) {
                Ok(retried) => {
                    for replacement in retried {
                        if let Some(report) =
                            reports.iter_mut().find(|r| r.path == replacement.path)
                        {
                            *report = replacement;
                        }
                    }
                }
                Err(error) => {
                    for report in reports
                        .iter_mut()
                        .filter(|r| r.error.as_ref().is_some_and(|e| win::permission_error(e)))
                    {
                        report.error = Some(error.clone());
                        progress(report);
                    }
                }
            }
            Ok(reports)
        }
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn identifiers_and_account_identity() {
        let first = new_token().unwrap();
        assert_ne!(first, new_token().unwrap());
        assert!(job_path(Path::new("C:\\data"), &first).is_ok());
        assert!(job_path(Path::new("C:\\data"), "..\\Windows").is_err());
        assert!(!win::user_sid().unwrap().is_empty());
        println!("Elevated test process: {}", win::elevated().unwrap());
    }

    #[test]
    fn scoped_request_progress_and_validation() {
        let root =
            std::env::temp_dir().join(format!("FolderStudio-worker-{}", new_token().unwrap()));
        let folder = root.join("folder");
        fs::create_dir_all(&folder).unwrap();
        let store = Store::open(root.join("data")).unwrap();
        let token = new_token().unwrap();
        let job = job_path(&store.home, &token).unwrap();
        fs::create_dir_all(&job).unwrap();
        let request = Request {
            owner: win::user_sid().unwrap(),
            paths: vec![win::display(&folder), win::display(&root.join("missing"))],
            action: Action::Apply(crate::tests::sample()),
        };
        let data = store::json(&request).unwrap();
        win::atomic(&job.join("request.json"), &data, false).unwrap();
        assert!(execute_request(&store, &token, &"0".repeat(64)).is_err());
        assert!(!folder.join("desktop.ini").exists());
        execute_request(&store, &token, &render::hash(&data)).unwrap();
        let reply: Reply =
            serde_json::from_slice(&store::read(&job.join("reply.json"), 1024 * 1024).unwrap())
                .unwrap();
        let reports = reply.outcome.unwrap();
        assert_eq!(reports.len(), 2);
        assert!(reports[0].error.is_none() && reports[1].error.is_some());
        let mut delivered = 0;
        let mut count = 0;
        deliver_progress(&job, &mut delivered, &mut |_| count += 1);
        deliver_progress(&job, &mut delivered, &mut |_| count += 1);
        assert_eq!(count, 2);
        let bad = Request {
            owner: vec![0],
            ..request
        };
        assert!(validate_request(&bad).is_err());
        assert!(store
            .batch(vec![win::display(&folder)], Action::Restore, |_| {})
            .unwrap()[0]
            .error
            .is_none());
        cleanup(&job);
        drop(store);
        fs::remove_dir_all(root).unwrap();
    }
}
