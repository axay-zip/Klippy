use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::crypto::restrict_file_permissions;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub custom_shortcut: String,
    pub favorites_filter_key: String,
    pub max_history_items: usize,
    pub max_item_bytes: usize,
    pub paste_on_hotkey_select: bool,
    pub autostart: bool,
    pub monitoring_paused: bool,
    pub theme: String,
    pub excluded_apps: Vec<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            custom_shortcut: default_shortcut(),
            favorites_filter_key: "Tab".to_string(),
            max_history_items: 500,
            max_item_bytes: 10 * 1024 * 1024,
            paste_on_hotkey_select: true,
            autostart: false,
            monitoring_paused: false,
            theme: "dark".to_string(),
            excluded_apps: vec![
                "1password".to_string(),
                "bitwarden".to_string(),
                "keepassxc".to_string(),
            ],
        }
    }
}

pub fn default_shortcut() -> String {
    #[cfg(target_os = "macos")]
    {
        "Command+Shift+V".to_string()
    }
    #[cfg(not(target_os = "macos"))]
    {
        "Ctrl+Shift+V".to_string()
    }
}

impl AppConfig {
    pub fn load_or_default(path: &Path) -> Self {
        let Ok(raw) = std::fs::read_to_string(path) else {
            return Self::default();
        };
        serde_json::from_str(&raw).unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        std::fs::write(path, json)?;
        restrict_file_permissions(path)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_roundtrip_persists_custom_shortcut_and_limits() {
        let dir = std::env::temp_dir().join(format!("klippy_cfg_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("config.json");
        let _ = std::fs::remove_file(&path);

        let cfg = AppConfig {
            custom_shortcut: "Alt+Shift+C".to_string(),
            favorites_filter_key: "f".to_string(),
            max_history_items: 250,
            ..Default::default()
        };
        cfg.save(&path).unwrap();

        let loaded = AppConfig::load_or_default(&path);
        assert_eq!(loaded.custom_shortcut, "Alt+Shift+C");
        assert_eq!(loaded.favorites_filter_key, "f");
        assert_eq!(loaded.max_history_items, 250);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
