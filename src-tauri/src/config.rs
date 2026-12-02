use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// What Discord shows after "Listening to" in the member list.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum StatusLine {
    Song,
    Artist,
    App,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Config {
    pub enabled: bool,
    pub hide_on_pause: bool,
    pub status_line: StatusLine,
    pub show_button: bool,
    /// Off by default: the user decides whether to show album covers.
    pub show_cover: bool,
    pub autostart_asked: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: true,
            hide_on_pause: true,
            status_line: StatusLine::Song,
            show_button: true,
            show_cover: false,
            autostart_asked: false,
        }
    }
}

impl Config {
    pub fn load(path: &PathBuf) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &PathBuf) {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, json);
        }
    }
}
