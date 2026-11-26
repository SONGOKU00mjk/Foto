// SPDX-License-Identifier: GPL-3.0-only
//! Persistent state: last wallpaper, used by the picker and CLI.

use serde::{Deserialize, Serialize};

use crate::xdg;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WallpaperState {
    pub version: u32,
    pub path: Option<String>,
    pub backend: Option<String>,
    pub applied_at: u64,
    pub output: Option<String>,
}

impl WallpaperState {
    pub fn path() -> std::path::PathBuf {
        xdg::state_dir().join("wallpaper.json")
    }

    pub fn load() -> Self {
        xdg::read_json(&Self::path()).unwrap_or_default()
    }

    pub fn save(&self) {
        if let Err(err) = xdg::write_json(&Self::path(), self) {
            tracing::warn!("cannot save wallpaper state: {err}");
        }
    }

    pub fn record(&mut self, path: &std::path::Path, backend: &str, output: Option<&str>) {
        self.version = 1;
        self.path = Some(path.to_string_lossy().to_string());
        self.backend = Some(backend.to_string());
        self.output = output.map(str::to_string);
        self.applied_at = crate::search::now_secs();
        self.save();
    }
}
