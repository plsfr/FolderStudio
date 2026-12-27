use crate::{store, win, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Deserialize, Serialize)]
struct Location {
    directory: String,
}

/// Store the containing directory so the next dialog shows sibling folders.
/// This preference is independent of appearance settings and their save queue.
pub fn select(home: &Path, paths: &[String]) -> Result<Vec<String>> {
    let Some(input) = paths.first() else {
        return Ok(Vec::new());
    };
    let folder = win::target(input, home)?;
    if let Some(parent) = folder.parent() {
        let preference = Location {
            directory: win::display(parent),
        };
        win::atomic(&home.join("picker.json"), &store::json(&preference)?, true)?;
    }
    Ok(vec![win::display(&folder)])
}

pub fn directory(home: &Path) -> Option<PathBuf> {
    let bytes = store::read(&home.join("picker.json"), 65536).ok()?;
    let preference: Location = serde_json::from_slice(&bytes).ok()?;
    // A folder may have been moved or removed since the previous launch.
    Path::new(&preference.directory)
        .ancestors()
        .find_map(|ancestor| win::canonical(&ancestor.to_string_lossy(), true).ok())
}
