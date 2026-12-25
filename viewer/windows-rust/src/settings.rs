//! Non-secret application settings persistence (`settings.json`).
//!
//! Passwords, decrypt keys and EasyLive tokens do not belong in settings.
//! The Windows credential store holds remembered cloud sessions.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SavedTile {
    pub source: String,
    pub channel: u16,
    pub stream: u8,
    pub auto: bool,
    pub rotation: u16,
    pub live: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct View {
    pub layout: String,
    pub fill: bool,
    pub slots: Vec<Option<SavedTile>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SavedSource {
    pub source_id: String,
    pub name: String,
    /// `"lan"` or `"rtsp"` (EasyLive accounts are re-authenticated in memory).
    pub kind: String,
    #[serde(default)]
    pub host: String,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub url: String,
    #[serde(default = "default_channels")]
    pub channel_count: usize,
}

fn default_port() -> u16 {
    3000
}

fn default_channels() -> usize {
    16
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AppSettings {
    #[serde(default = "default_layout")]
    pub layout: String,
    /// `1` = Substream (multi-view), `0` = Mainstream (HD).
    #[serde(default = "default_stream")]
    pub default_stream: u8,
    #[serde(default)]
    pub allow_relay: bool,
    #[serde(default = "default_true")]
    pub auto_reconnect: bool,
    #[serde(default = "default_rotate_interval")]
    pub rotate_interval: u32,
    /// `"all"` or `"selected"`
    #[serde(default = "default_rotate_scope")]
    pub rotate_scope: String,
    #[serde(default = "default_true")]
    pub rotate_pause_maximized: bool,
    #[serde(default)]
    pub custom_sources: Vec<SavedSource>,
    #[serde(default)]
    pub colors: BTreeMap<String, [u8; 3]>,
    #[serde(default)]
    pub views: BTreeMap<String, View>,
    #[serde(default)]
    pub last_grid: Option<View>,
    #[serde(default)]
    pub remembered: Vec<String>,
    #[serde(default = "default_true")]
    pub resume_live: bool,
    #[serde(default = "default_true")]
    pub auto_quality: bool,
    #[serde(default = "default_true")]
    pub prefetch: bool,
    #[serde(default)]
    pub fill: bool,
    #[serde(default)]
    pub skip_inactive: bool,
    #[serde(default)]
    pub always_fill: bool,
}

fn default_layout() -> String {
    "2x2".into()
}
fn default_stream() -> u8 {
    1
}
fn default_true() -> bool {
    true
}
fn default_rotate_interval() -> u32 {
    10
}
fn default_rotate_scope() -> String {
    "all".into()
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            layout: default_layout(),
            default_stream: default_stream(),
            allow_relay: false,
            auto_reconnect: true,
            rotate_interval: default_rotate_interval(),
            rotate_scope: default_rotate_scope(),
            rotate_pause_maximized: true,
            custom_sources: Vec::new(),
            colors: BTreeMap::new(),
            views: BTreeMap::new(),
            last_grid: None,
            remembered: Vec::new(),
            resume_live: true,
            auto_quality: true,
            prefetch: true,
            fill: false,
            skip_inactive: false,
            always_fill: false,
        }
    }
}

pub fn default_settings_path() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            return dir.join("settings.json");
        }
    }
    PathBuf::from("settings.json")
}

pub fn load_settings(path: &Path) -> AppSettings {
    let Ok(raw) = fs::read_to_string(path) else {
        return AppSettings::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn save_settings(path: &Path, settings: &AppSettings) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            let _ = fs::create_dir_all(parent);
        }
    }
    let json = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_roundtrip_contains_no_secrets() {
        let mut s = AppSettings::default();
        s.layout = "4x3".into();
        s.rotate_interval = 15;
        s.custom_sources.push(SavedSource {
            source_id: "lan-1".into(),
            name: "Office NVR".into(),
            kind: "lan".into(),
            host: "192.168.1.100".into(),
            port: 3000,
            username: "viewer".into(),
            url: String::new(),
            channel_count: 16,
        });
        let json = serde_json::to_string(&s).unwrap();
        assert!(!json.contains("password"));
        assert!(!json.contains("token"));
        assert!(!json.contains("decrypt"));

        let parsed: AppSettings = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, s);
    }
}
