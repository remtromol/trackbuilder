use bevy::prelude::Resource;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::model::project::CircuitProject;

#[derive(Resource, Debug, Clone, Serialize, Deserialize)]
pub struct AppPreferences {
    pub last_folder: Option<PathBuf>,
    pub window_width: f32,
    pub window_height: f32,
    pub split_ratio: f32,
}

impl Default for AppPreferences {
    fn default() -> Self {
        Self {
            last_folder: None,
            window_width: 1440.0,
            window_height: 900.0,
            split_ratio: 0.50,
        }
    }
}

impl AppPreferences {
    fn project_dirs() -> Option<ProjectDirs> {
        ProjectDirs::from("com", "fimcircuitstudio", "FIMCircuitStudio3D")
    }

    pub fn config_path() -> Option<PathBuf> {
        Self::project_dirs().map(|d| d.config_dir().join("preferences.json"))
    }

    pub fn autosave_path() -> Option<PathBuf> {
        Self::project_dirs().map(|d| d.data_local_dir().join("crash_recovery.autosave.json"))
    }

    pub fn load() -> Self {
        let Some(path) = Self::config_path() else {
            return Self::default();
        };
        std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        if let Some(path) = Self::config_path() {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if let Ok(json) = serde_json::to_string_pretty(self) {
                let _ = std::fs::write(path, json);
            }
        }
    }

    pub fn write_autosave(project: &CircuitProject) {
        if let Some(path) = Self::autosave_path() {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if let Ok(json) = serde_json::to_string(project) {
                let _ = std::fs::write(path, json);
            }
        }
    }
}

#[derive(Resource, Default)]
pub struct RecoveryPromptState {
    pub pending_autosave: Option<PathBuf>,
}

impl RecoveryPromptState {
    pub fn detect() -> Self {
        let pending_autosave = AppPreferences::autosave_path().filter(|p| p.exists());
        Self { pending_autosave }
    }
}
