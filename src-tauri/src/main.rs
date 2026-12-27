#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod ini;
mod operations;
mod picker;
mod render;
mod stock;
mod store;
#[cfg(test)]
mod tests;
mod win;
use render::{Renderer, Style};
use serde::{Deserialize, Serialize};
use std::sync::{atomic::Ordering, Arc};
use store::{Action, Entry, Report, Store};
use tauri::{AppHandle, Emitter, Manager, State};
type Result<T> = std::result::Result<T, String>;
type Data = Arc<Store>;
async fn worker<T: Send + 'static>(f: impl FnOnce() -> Result<T> + Send + 'static) -> Result<T> {
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| e.to_string())?
}
#[derive(Serialize, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
struct Preset {
    name: String,
    style: Style,
}
impl Preset {
    fn validate(&self) -> Result<()> {
        if self.name.trim().is_empty()
            || self.name.chars().count() > 80
            || self.name.chars().any(|c| c.is_control())
        {
            return Err("Use a name of 1–80 characters".into());
        }
        self.style.validate()
    }
}
fn default_language() -> String {
    "en".into()
}

fn default_font() -> String {
    "nunito".into()
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Settings {
    #[serde(default)]
    centered: bool,
    style: Style,
    theme: String,
    #[serde(default = "default_language")]
    language: String,
    #[serde(default = "default_font")]
    font: String,
    density: u32,
    colors: Vec<String>,
    recent: Vec<String>,
    favorites: Vec<String>,
    saved: Vec<String>,
    presets: Vec<Preset>,
    library: i32,
}
impl Settings {
    fn validate(&self) -> Result<()> {
        self.style.validate()?;
        if !matches!(self.theme.as_str(), "dark" | "light" | "system")
            || !matches!(self.font.as_str(), "nunito" | "rubik" | "manrope")
            || !matches!(self.language.as_str(), "en" | "ru")
            || !(36..=80).contains(&self.density)
            || !(-1..=5).contains(&self.library)
            || self.presets.len() > 500
            || self.favorites.len() > 15000
            || self.colors.len() > 32
            || self.recent.len() > 64
            || self.saved.len() > 512
        {
            return Err("Invalid settings".into());
        }
        for p in &self.presets {
            p.validate()?;
        }
        for c in self.colors.iter().chain(&self.saved) {
            if c.len() != 7 || !c.starts_with('#') || !c[1..].bytes().all(|b| b.is_ascii_hexdigit())
            {
                return Err("Invalid color".into());
            }
        }
        for id in self.recent.iter().chain(&self.favorites) {
            let mut s = self.style.clone();
            s.symbol = id.clone();
            s.whole = false;
            s.validate()?;
        }
        Ok(())
    }
}
#[derive(Serialize)]
struct Initial {
    settings: Option<Settings>,
    history: Vec<Entry>,
    windows: bool,
    menu: bool,
    administrator: bool,
    folders: Vec<String>,
}
#[tauri::command]
async fn initial(data: State<'_, Data>) -> Result<Initial> {
    let s = data.inner().clone();
    worker(move || {
        let file = s.home.join("settings.json");
        let settings = if file.exists() {
            let mut v: Settings = serde_json::from_slice(&store::read(&file, 4 * 1024 * 1024)?)
                .map_err(|e| e.to_string())?;
            if !v.centered {
                for preset in &mut v.presets {
                    preset.style.migrate_position();
                }
            }
            v.validate()?;
            Some(v)
        } else {
            None
        };
        let history = s.db.lock().unwrap().history.clone();
        let folders = std::env::args()
            .skip(1)
            .filter(|v| win::target(v, &s.home).is_ok())
            .take(1)
            .collect();
        Ok(Initial {
            settings,
            history,
            windows: stock::available(),
            menu: win::menu(None)?,
            administrator: win::elevated()?,
            folders,
        })
    })
    .await
}
#[tauri::command]
async fn settings(data: State<'_, Data>, value: Settings) -> Result<()> {
    let s = data.inner().clone();
    worker(move || {
        let _lock = s.settings.lock().unwrap();
        value.validate()?;
        win::atomic(&s.home.join("settings.json"), &store::json(&value)?, true)
    })
    .await
}
#[tauri::command]
async fn preview(data: State<'_, Data>, style: Style) -> Result<Vec<String>> {
    let s = data.inner().clone();
    worker(move || {
        let r = Renderer::new(&s, style)?;
        [256, 16, 24, 32, 48, 64]
            .into_iter()
            .map(|n| r.png(n).map(|p| render::url(&p)))
            .collect()
    })
    .await
}
#[tauri::command]
async fn browse(data: State<'_, Data>) -> Result<Vec<String>> {
    let s = data.inner().clone();
    worker(move || {
        let mut dialog = rfd::FileDialog::new();
        if let Some(directory) = picker::directory(&s.home) {
            dialog = dialog.set_directory(directory);
        }
        Ok(dialog
            .pick_folder()
            .into_iter()
            .map(|p| win::display(&p))
            .collect())
    })
    .await
}
#[tauri::command]
async fn select(data: State<'_, Data>, paths: Vec<String>) -> Result<Vec<String>> {
    let s = data.inner().clone();
    worker(move || {
        let _lock = s.settings.lock().unwrap();
        picker::select(&s.home, &paths)
    })
    .await
}
#[tauri::command]
async fn export(data: State<'_, Data>, style: Style) -> Result<()> {
    let s = data.inner().clone();
    worker(move || {
        let extension = "ico";
        let bytes = Renderer::new(&s, style)?.ico()?;
        let Some(path) = rfd::FileDialog::new()
            .set_file_name(format!("FolderStudio.{extension}"))
            .add_filter(extension, &[extension])
            .save_file()
        else {
            return Ok(());
        };
        if !path
            .extension()
            .is_some_and(|x| x.eq_ignore_ascii_case(extension))
        {
            return Err("Unexpected filename extension".into());
        }
        let dir = win::target(
            &path.parent().ok_or("Invalid location")?.to_string_lossy(),
            &s.home,
        )?;
        let destination = dir.join(path.file_name().ok_or("Invalid filename")?);
        if destination.exists() {
            win::identity(&destination)?;
            win::attrs(&destination)?;
        }
        win::atomic(&destination, &bytes, true)
    })
    .await
}
#[tauri::command]
async fn batch(
    data: State<'_, Data>,
    app: AppHandle,
    paths: Vec<String>,
    action: Action,
) -> Result<(Vec<Report>, Vec<Entry>)> {
    let s = data.inner().clone();
    worker(move || {
        let results = operations::batch(
            &s,
            paths,
            action,
            |r| {
                let _ = app.emit("progress", r);
            },
            || {
                let _ = app.emit("elevation", ());
            },
        )?;
        let entries = s.db.lock().unwrap().history.clone();
        Ok((results, entries))
    })
    .await
}
#[tauri::command]
fn cancel(data: State<'_, Data>) {
    data.cancel.store(true, Ordering::Release)
}
#[tauri::command]
async fn menu(enabled: bool) -> Result<bool> {
    worker(move || win::menu(Some(enabled))).await
}
fn uninstall(restore: bool) -> Result<()> {
    win::menu(Some(false))?;
    if restore {
        let s = Store::local()?;
        let paths = s.active();
        if !paths.is_empty()
            && operations::batch(&s, paths, Action::Restore, |_| {}, || {})?
                .iter()
                .any(|r| r.error.is_some())
        {
            return Err("Some folders require manual restoration".into());
        }
    }
    Ok(())
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("--folder-operation") {
        let args = std::env::args().collect::<Vec<_>>();
        let result = if args.len() == 4 {
            operations::worker(&args[2], &args[3])
        } else {
            Err("Invalid administrator operation".into())
        };
        std::process::exit(result.is_err() as i32);
    }
    match std::env::args().nth(1).as_deref() {
        Some("--restore-all") => std::process::exit(uninstall(true).is_err() as i32),
        Some("--remove-menu") => std::process::exit(uninstall(false).is_err() as i32),
        _ => (),
    }
    let store = match Store::local() {
        Ok(s) => Arc::new(s),
        Err(e) => {
            rfd::MessageDialog::new()
                .set_title("Folder Studio")
                .set_description(e)
                .show();
            return;
        }
    };
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
            let _ = app.emit("folders", args.into_iter().skip(1).collect::<Vec<_>>());
        }))
        .manage(store)
        .on_window_event(|w, e| {
            if let tauri::WindowEvent::DragDrop(tauri::DragDropEvent::Drop { paths, .. }) = e {
                let _ = w.emit(
                    "folders",
                    paths
                        .iter()
                        .map(|p| win::display(p))
                        .collect::<Vec<String>>(),
                );
            }
            if let tauri::WindowEvent::CloseRequested { api, .. } = e {
                if w.state::<Data>().busy.load(Ordering::Acquire) {
                    api.prevent_close();
                    let _ = w.emit("busy", ());
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            initial, settings, preview, browse, select, export, batch, cancel, menu
        ])
        .run(tauri::generate_context!())
        .expect("Cannot launch Folder Studio")
}
