use crate::{
    ini,
    render::{self, Renderer, Style},
    win, Result,
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{ErrorKind, Read, Write},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
    time::{SystemTime, UNIX_EPOCH},
};
use windows_sys::Win32::Storage::FileSystem::*;

pub fn read(path: &Path, max: usize) -> Result<Vec<u8>> {
    let mut buf = Vec::new();
    fs::File::open(path)
        .map_err(|e| e.to_string())?
        .take(max as u64 + 1)
        .read_to_end(&mut buf)
        .map_err(|e| e.to_string())?;
    if buf.len() > max {
        return Err("File is too large".into());
    }
    Ok(buf)
}
pub fn json<T: Serialize>(v: &T) -> Result<Vec<u8>> {
    serde_json::to_vec(v).map_err(|e| e.to_string())
}
fn load<T: for<'a> Deserialize<'a>>(path: &Path) -> Result<T> {
    serde_json::from_slice(&read(path, 64 * 1024 * 1024)?).map_err(|e| e.to_string())
}
fn save<T: Serialize>(path: &Path, v: &T) -> Result<()> {
    win::atomic(path, &json(v)?, true)
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Entry {
    #[serde(default)]
    centered: bool,
    pub path: String,
    pub id: String,
    pub key: String,
    pub time: u64,
    pub style: Style,
    pub preview: String,
    pub active: bool,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Db {
    pub history: Vec<Entry>,
}
impl Db {
    fn migrate(&mut self) {
        for entry in &mut self.history {
            if !entry.centered {
                entry.style.migrate_position();
                entry.centered = true;
            }
        }
    }
}
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
struct Snapshot {
    dir: u32,
    ini: Option<Vec<u8>>,
    attr: u32,
}
impl Snapshot {
    fn take(path: &Path) -> Result<Self> {
        let dir = win::attrs(path)?;
        let ini = path.join("desktop.ini");
        match fs::symlink_metadata(&ini) {
            Ok(m) => {
                let attr = win::attrs(&ini)?;
                if !m.is_file()
                    || attr
                        & !(FILE_ATTRIBUTE_HIDDEN
                            | FILE_ATTRIBUTE_ARCHIVE
                            | FILE_ATTRIBUTE_SYSTEM
                            | FILE_ATTRIBUTE_READONLY
                            | FILE_ATTRIBUTE_NORMAL
                            | FILE_ATTRIBUTE_NOT_CONTENT_INDEXED)
                        != 0
                {
                    return Err("desktop.ini has unsupported file attributes".into());
                }
                win::identity(&ini)?;
                Ok(Self {
                    dir,
                    ini: Some(read(&ini, 1024 * 1024)?),
                    attr,
                })
            }
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(Self {
                dir,
                ini: None,
                attr: 0,
            }),
            Err(e) => Err(e.to_string()),
        }
    }
    fn generated_icon(&self, home: &Path) -> Option<String> {
        let bytes = self.ini.as_ref()?.strip_prefix(&[255, 254])?;
        let text = String::from_utf16(
            &bytes
                .chunks_exact(2)
                .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
                .collect::<Vec<_>>(),
        )
        .ok()?;
        let path = text
            .lines()
            .find_map(|line| line.strip_prefix("IconResource="))?
            .strip_suffix(",0")?;
        let file = Path::new(path);
        if file.parent()? != home.join("generated") || file.extension()?.to_str()? != "ico" {
            return None;
        }
        let hash = file.file_stem()?.to_str()?;
        (hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit())).then(|| path.to_owned())
    }
    fn matches(&self, other: &Self) -> bool {
        self.ini == other.ini && self.dir & 7 == other.dir & 7 && self.attr & 7 == other.attr & 7
    }
    fn write(&self, path: &Path, existing: bool) -> Result<()> {
        let file = path.join("desktop.ini");
        let previous = if existing {
            Some(win::attrs(&file)?)
        } else {
            None
        };
        if let Some(flags) = previous.filter(|flags| flags & FILE_ATTRIBUTE_READONLY != 0) {
            win::set_attrs(&file, flags & !FILE_ATTRIBUTE_READONLY)?;
        }
        let result = if let Some(data) = &self.ini {
            // Keep the existing file object: replacing it can merge its ACL
            // with inherited permissions and change its owner. The durable
            // recovery journal protects this write against interruption.
            let written = if existing {
                (|| -> std::io::Result<()> {
                    let mut handle = fs::OpenOptions::new().write(true).open(&file)?;
                    handle.write_all(data)?;
                    handle.set_len(data.len() as u64)?;
                    handle.sync_all()
                })()
                .map_err(|e| e.to_string())
            } else {
                win::atomic(&file, data, false)
            };
            written.and_then(|_| win::set_attrs(&file, self.attr))
        } else if existing {
            fs::remove_file(&file).map_err(|e| e.to_string())
        } else {
            Ok(())
        };
        if let Err(error) = result {
            if let Some(flags) = previous {
                let _ = win::set_attrs(&file, flags);
            }
            return Err(error);
        }
        let attrs = win::attrs(path)?;
        if attrs & 7 != self.dir & 7 {
            win::set_attrs(path, attrs & !7 | self.dir & 7)?;
        }
        Ok(())
    }
}
#[derive(Deserialize, Serialize)]
struct Change {
    path: String,
    id: String,
    before: Snapshot,
    after: Snapshot,
}
#[derive(Deserialize, Serialize)]
struct Pending {
    change: Change,
    next: Db,
}
pub struct Store {
    pub home: PathBuf,
    pub db: Mutex<Db>,
    pub cancel: AtomicBool,
    pub busy: AtomicBool,
    pub settings: Mutex<()>,
}
pub struct BusyGuard<'a>(&'a AtomicBool);
impl Drop for BusyGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}
impl Store {
    pub fn open(home: PathBuf) -> Result<Self> {
        for dir in ["generated", "cache", "backups", "presets"] {
            fs::create_dir_all(home.join(dir)).map_err(|e| e.to_string())?;
        }
        let _lock = win::operation_lock(&home)?;
        let mut db: Db = if home.join("folders.db").exists() {
            load(&home.join("folders.db"))?
        } else {
            Db::default()
        };
        db.migrate();
        let store = Self {
            home: home.clone(),
            db: Mutex::new(db),
            busy: AtomicBool::new(false),
            cancel: AtomicBool::new(false),
            settings: Mutex::new(()),
        };
        if let Err(error) = store.recover() {
            // Recovery that needs protected-folder access is completed by the
            // same scoped administrator worker as the next requested operation.
            if !win::permission_error(&error) {
                return Err(error);
            }
        }
        Ok(store)
    }
    pub fn local() -> Result<Self> {
        Self::open(
            PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("Missing LocalAppData")?)
                .join("FolderStudio"),
        )
    }
    pub fn reload(&self) -> Result<()> {
        let _lock = win::operation_lock(&self.home)?;
        let mut db: Db = if self.home.join("folders.db").exists() {
            load(&self.home.join("folders.db"))?
        } else {
            Db::default()
        };
        db.migrate();
        *self.db.lock().unwrap() = db;
        Ok(())
    }
    pub fn begin(&self) -> Result<BusyGuard<'_>> {
        if self.busy.swap(true, Ordering::AcqRel) {
            return Err("Another operation is running".into());
        }
        self.cancel.store(false, Ordering::Release);
        Ok(BusyGuard(&self.busy))
    }
    pub fn pending_needs_elevation(&self) -> bool {
        let pending = self.home.join("pending.json");
        load::<Pending>(&pending)
            .ok()
            .is_some_and(|p| win::needs_elevation(Path::new(&p.change.path)))
    }
    pub fn asset(&self, dir: &str, name: &str, data: &[u8]) -> Result<()> {
        let path = self.home.join(dir).join(name);
        if path.exists() {
            if read(&path, data.len())? != data {
                return Err("Existing asset is damaged".into());
            }
            return Ok(());
        }
        win::atomic(&path, data, false)
    }
    pub fn image(&self, id: &str) -> Result<Vec<u8>> {
        if !render::custom(id) {
            return Err("Invalid image ID".into());
        }
        let data = read(&self.home.join("cache").join(&id[1..]), 16 * 1024 * 1024)?;
        if render::hash(&data) != id[1..] {
            return Err("Image hash mismatch".into());
        }
        Ok(data)
    }
    fn recover(&self) -> Result<()> {
        let pending = self.home.join("pending.json");
        if !pending.exists() {
            return Ok(());
        }
        let mut record: Pending = load(&pending)?;
        record.next.migrate();
        let c = &record.change;
        let path = win::target(&c.path, &self.home)?;
        if win::identity(&path)? != c.id {
            return Err("Recovery blocked by changed folder identity".into());
        }
        let current = Snapshot::take(&path)?;
        if current.matches(&c.after) {
            save(&self.home.join("folders.db"), &record.next)?;
            *self.db.lock().unwrap() = record.next;
        } else if !current.matches(&c.before) {
            if current.ini != c.after.ini && current.ini != c.before.ini {
                return Err("Recovery requires review of pending.json".into());
            }
            c.before.write(&path, current.ini.is_some())?;
        }
        fs::remove_file(pending).map_err(|e| e.to_string())?;
        if let Some(icon) = Snapshot::take(&path)?.generated_icon(&self.home) {
            win::publish_icon(&path, &icon)?;
        }
        win::refresh(&path);
        Ok(())
    }
    fn commit(&self, path: &Path, change: Change, next: Db) -> Result<()> {
        let pending = self.home.join("pending.json");
        if pending.exists() {
            return Err("Restart Folder Studio to recover the previous change".into());
        }
        win::atomic(
            &pending,
            &json(&Pending {
                change: Change {
                    path: change.path.clone(),
                    id: change.id.clone(),
                    before: change.before.clone(),
                    after: change.after.clone(),
                },
                next: next.clone(),
            })?,
            false,
        )?;
        let current = Snapshot::take(path)?;
        if current != change.before || win::identity(path)? != change.id {
            let _ = fs::remove_file(&pending);
            return Err("Folder changed during the operation".into());
        }
        let result = change
            .after
            .write(path, current.ini.is_some())
            .and_then(|_| {
                if let Some(icon) = change.after.generated_icon(&self.home) {
                    win::publish_icon(path, &icon)?;
                    // Keep the journal and the on-disk file byte-identical if the
                    // Shell rewrites the INI in a different format.
                    let current = Snapshot::take(path)?;
                    if !current.matches(&change.after) {
                        change.after.write(path, current.ini.is_some())?;
                    }
                }
                save(&self.home.join("folders.db"), &next)
            });
        if let Err(e) = result {
            let state = Snapshot::take(path)?;
            if state.ini != change.after.ini && state.ini != change.before.ini {
                return Err(format!("{e}. Folder changed during rollback."));
            }
            if state != change.before {
                change.before.write(path, state.ini.is_some())?;
            }
            let _ = fs::remove_file(pending);
            return Err(e);
        }
        *self.db.lock().unwrap() = next;
        fs::remove_file(pending).map_err(|e| e.to_string())?;
        win::refresh(path);
        Ok(())
    }
    pub fn prepare(&self, style: Style) -> Result<Appearance> {
        let renderer = Renderer::new(self, style.clone())?;
        let ico = renderer.ico()?;
        let name = format!("{}.ico", render::hash(&ico));
        self.asset("generated", &name, &ico)?;
        Ok(Appearance {
            style,
            icon: win::display(&self.home.join("generated").join(name)),
            preview: render::url(&renderer.png(48)?),
        })
    }
    pub fn change(
        &self,
        input: &str,
        action: &Action,
        appearance: Option<&Appearance>,
    ) -> Result<()> {
        let path = win::target(input, &self.home)?;
        let id = win::identity(&path)?;
        let before = Snapshot::take(&path)?;
        let mut next = self.db.lock().unwrap().clone();
        let indices = next
            .history
            .iter()
            .enumerate()
            .filter(|(_, r)| r.active && r.id == id)
            .map(|(i, _)| i)
            .collect::<Vec<_>>();
        let get = |idx: usize| -> Result<Change> {
            let key = &next.history[idx].key;
            if key.len() != 64 || !key.bytes().all(|v| v.is_ascii_hexdigit()) {
                return Err("Invalid backup key".into());
            }
            let change: Change = load(&self.home.join("backups").join(key))?;
            if change.id != id {
                return Err("Backup identity mismatch".into());
            }
            Ok(change)
        };
        let latest = indices.last().map(|idx| get(*idx)).transpose()?;
        if latest.as_ref().is_some_and(|c| !before.matches(&c.after)) {
            return Err(
                "desktop.ini changed outside Folder Studio. Review the backup before restoring."
                    .into(),
            );
        }
        let name = win::display(&path);
        let after = if let Some(a) = appearance {
            let state = Snapshot {
                dir: before.dir | 1,
                ini: Some(ini::update(before.ini.as_deref().unwrap_or(&[]), &a.icon)?),
                attr: before.attr | 6,
            };
            if state.matches(&before) && latest.is_some() {
                win::publish_icon(&path, &a.icon)?;
                win::refresh(&path);
                return Ok(());
            }
            let time = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64;
            let data = json(&Change {
                path: name.clone(),
                id: id.clone(),
                before: before.clone(),
                after: state.clone(),
            })?;
            let key = render::hash(&data);
            self.asset("backups", &key, &data)?;
            next.history.push(Entry {
                centered: true,
                path: name.clone(),
                id: id.clone(),
                time,
                key,
                style: a.style.clone(),
                preview: a.preview.clone(),
                active: true,
            });
            state
        } else {
            let idx = match action {
                Action::Undo => indices.last(),
                Action::Restore => indices.first(),
                Action::Previous(key) => indices.iter().find(|i| next.history[**i].key == *key),
                Action::Apply(_) => None,
            }
            .ok_or("No matching backup. If the folder moved, select it at its new location.")?;
            let backup = get(*idx)?;
            for i in indices.iter().filter(|i| **i >= *idx) {
                next.history[*i].active = false;
            }
            backup.before
        };
        for item in next.history.iter_mut().filter(|r| r.id == id && r.active) {
            item.path = name.clone();
        }
        self.commit(
            &path,
            Change {
                path: name,
                id,
                before,
                after,
            },
            next,
        )
    }
    pub fn active(&self) -> Vec<String> {
        let mut ids = std::collections::HashSet::new();
        self.db
            .lock()
            .unwrap()
            .history
            .iter()
            .rev()
            .filter(|r| r.active && ids.insert(r.id.clone()))
            .map(|r| r.path.clone())
            .collect()
    }
    pub fn batch(
        &self,
        paths: Vec<String>,
        action: Action,
        progress: impl FnMut(&Report),
    ) -> Result<Vec<Report>> {
        let _busy = self.begin()?;
        self.batch_inner(paths, action, progress)
    }
    pub(crate) fn batch_inner(
        &self,
        paths: Vec<String>,
        action: Action,
        mut progress: impl FnMut(&Report),
    ) -> Result<Vec<Report>> {
        if paths.is_empty() || paths.len() > 10000 {
            return Err("Select 1–10,000 folders".into());
        }
        let _lock = win::operation_lock(&self.home)?;
        self.recover()?;
        if self.home.join("folders.db").exists() {
            let mut db: Db = load(&self.home.join("folders.db"))?;
            db.migrate();
            *self.db.lock().unwrap() = db;
        }
        let appearance = match &action {
            Action::Apply(s) => Some(self.prepare(s.clone())?),
            _ => None,
        };
        let mut results = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for path in paths {
            if self.cancel.load(Ordering::Acquire) {
                break;
            }
            if !seen.insert(path.to_lowercase()) {
                continue;
            }
            let error = self.change(&path, &action, appearance.as_ref()).err();
            let report = Report { path, error };
            progress(&report);
            results.push(report);
        }
        Ok(results)
    }
}
pub struct Appearance {
    style: Style,
    icon: String,
    preview: String,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Action {
    Apply(Style),
    Restore,
    Undo,
    Previous(String),
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Report {
    pub path: String,
    pub error: Option<String>,
}
