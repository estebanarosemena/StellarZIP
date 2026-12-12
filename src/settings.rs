//! Settings: one JSON file shared by every window. Portable copies (a `portable` file next to the program) keep it beside the program.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    // sounds
    pub sounds: bool,
    pub volume: f32,
    pub sound_ui: bool,
    pub sound_alerts: bool,
    pub sound_tasks: bool,
    pub sound_system: bool,
    // background
    pub stars: bool,
    pub star_count: u32,
    pub nebula: bool,
    // animation: "min" | "normal" | "max"
    pub intensity: String,
    pub lite: bool,
    // extraction
    pub overwrite: String,       // rename | replace | skip
    pub dest_mode: String,       // folder (a folder named like the archive, next to it) | here | fixed
    pub dest_fixed: String,
    pub open_after_extract: bool,
    pub open_after_create: bool,
    // compression defaults
    pub format: String, // ZIP, 7Z, TAR.GZ ...
    pub level: i32,     // 0 store, 1 fast, 2 normal, 3 best
    pub delete_after_create: bool,
    pub remember_window: bool,
    pub window: [i32; 4], // x y w h (0 = unset)
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            sounds: true,
            volume: 0.6,
            sound_ui: true,
            sound_alerts: true,
            sound_tasks: true,
            sound_system: true,
            stars: true,
            star_count: 90,
            nebula: true,
            intensity: "normal".into(),
            lite: false,
            overwrite: "rename".into(),
            dest_mode: "folder".into(),
            dest_fixed: String::new(),
            open_after_extract: true,
            open_after_create: false,
            format: "ZIP".into(),
            level: 2,
            delete_after_create: false,
            remember_window: true,
            window: [0, 0, 0, 0],
        }
    }
}

pub fn is_portable() -> bool {
    std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.join("portable").exists() || p.join("portable.txt").exists())).unwrap_or(false)
}

pub fn data_dir() -> PathBuf {
    if is_portable() {
        if let Some(p) = std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.join("StellarZIP-data"))) {
            return p;
        }
    }
    directories::ProjectDirs::from("", "", "StellarZIP").map(|d| d.config_dir().to_path_buf()).unwrap_or_else(|| PathBuf::from("."))
}

fn file() -> PathBuf {
    data_dir().join("settings.json")
}

impl Settings {
    pub fn load() -> Settings {
        std::fs::read_to_string(file()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
    }

    pub fn stamp() -> Option<std::time::SystemTime> {
        std::fs::metadata(file()).ok().and_then(|m| m.modified().ok())
    }

    /// Writes through a temporary file so another window never reads half of it.
    pub fn save(&self) {
        let p = file();
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let tmp = p.with_extension("json.tmp");
        if let Ok(s) = serde_json::to_string_pretty(self) {
            if std::fs::write(&tmp, s).is_ok() {
                let _ = std::fs::rename(&tmp, &p);
            }
        }
    }

    /// The animation factor: 0 = none, 1 = normal, 1.5 = slower and more cinematic.
    pub fn factor(&self) -> f32 {
        match self.intensity.as_str() {
            "min" => 0.0,
            "max" => 1.4,
            _ => 1.0,
        }
    }
}
