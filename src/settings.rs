use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub port: u16,
    pub dark: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            port: 10808,
            dark: false,
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        let Ok(path) = settings_path() else {
            return Self::default();
        };
        std::fs::read_to_string(path)
            .ok()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let Ok(path) = settings_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(raw) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, raw);
        }
    }
}

pub fn config_dir() -> Option<PathBuf> {
    directories::ProjectDirs::from("", "", "Joukaa").map(|dirs| dirs.config_dir().to_path_buf())
}

fn settings_path() -> anyhow::Result<PathBuf> {
    Ok(config_dir()
        .ok_or_else(|| anyhow::anyhow!("config directory is not available"))?
        .join("settings.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_port_and_theme() {
        let settings = Settings::default();
        assert_eq!(settings.port, 10808);
        assert!(!settings.dark);
    }

    #[test]
    fn ignores_removed_fields() {
        let settings: Settings =
            serde_json::from_str(r#"{"port":1234,"tls":"Off","upstream":"http://x","dark":true}"#)
                .unwrap();
        assert_eq!(settings.port, 1234);
        assert!(settings.dark);
    }
}
