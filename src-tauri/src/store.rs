//! Settings on disk, and layouts as files to share.

use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use trackpad_core::{Config, Layout};

pub struct Store {
    path: PathBuf,
}

impl Store {
    pub fn new(folder: PathBuf) -> Self {
        Self { path: folder.join("settings.json") }
    }

    /// Loads the settings. A file that can't be read is set aside rather than
    /// overwritten.
    pub fn load(&self) -> Config {
        let mut config = match fs::read_to_string(&self.path) {
            Ok(text) => serde_json::from_str(&text).unwrap_or_else(|error| {
                eprintln!("Settings can't be read, starting fresh: {error}");
                let _ = fs::rename(&self.path, self.path.with_extension("broken.json"));
                Config::default()
            }),
            Err(_) => Config::default(),
        };
        config.tidy();
        config
    }

    /// Writes to a second file first, so a crash can't leave half a file.
    pub fn save(&self, config: &Config) -> io::Result<()> {
        if let Some(folder) = self.path.parent() {
            fs::create_dir_all(folder)?;
        }
        let draft = self.path.with_extension("draft.json");
        fs::write(&draft, serde_json::to_vec_pretty(config)?)?;
        fs::rename(&draft, &self.path)
    }
}

const KIND: &str = "trackpad-controls-layout";

#[derive(Serialize, Deserialize)]
struct LayoutFile {
    kind: String,
    version: u32,
    layout: Layout,
}

pub fn export_layout(path: &Path, layout: Layout) -> Result<(), String> {
    let file = LayoutFile { kind: KIND.into(), version: 1, layout };
    let text = serde_json::to_vec_pretty(&file).map_err(|error| error.to_string())?;
    fs::write(path, text).map_err(|error| error.to_string())
}

pub fn import_layout(path: &Path) -> Result<Layout, String> {
    let text = fs::read_to_string(path).map_err(|error| error.to_string())?;
    let file: LayoutFile = serde_json::from_str(&text)
        .ok()
        .filter(|file: &LayoutFile| file.kind == KIND)
        .ok_or("This file isn’t a Trackpad Controls layout.")?;
    let mut layout = file.layout;
    layout.tidy();
    Ok(layout)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("tpc-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn settings_are_kept() {
        let store = Store::new(folder("kept").join("new"));
        let config = Config { haptics: false, ..Default::default() };
        store.save(&config).unwrap();
        assert_eq!(store.load(), config);
    }

    #[test]
    fn broken_settings_are_set_aside() {
        let folder = folder("broken");
        fs::write(folder.join("settings.json"), "{ nope").unwrap();
        assert_eq!(Store::new(folder.clone()).load(), Config::default());
        assert!(folder.join("settings.broken.json").exists());
    }

    #[test]
    fn layouts_travel_and_other_files_are_refused() {
        let folder = folder("layouts");
        let path = folder.join("a.json");
        export_layout(&path, Layout::everything()).unwrap();
        assert_eq!(import_layout(&path).unwrap(), Layout::everything());
        fs::write(&path, r#"{"kind":"other","version":1,"layout":{}}"#).unwrap();
        assert!(import_layout(&path).is_err());
    }
}
