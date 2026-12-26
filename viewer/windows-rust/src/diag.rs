//! Privacy-safe persistent diagnostic log for debugging P2P(A) stream issues.
//! Never write passwords, usernames, tokens, decrypt keys, or raw account IDs.
use chrono::Local;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    process::Command,
    sync::{Mutex, OnceLock},
};

const MAX_LOG_BYTES: u64 = 2 * 1024 * 1024;
const LOG_FILE_NAME: &str = "p2pa-debug.log";
const PREV_LOG_FILE_NAME: &str = "p2pa-debug.prev.log";

struct FileLogger {
    path: PathBuf,
    max_bytes: u64,
    file: Option<File>,
    written: u64,
    started: bool,
}

impl FileLogger {
    fn new(path: PathBuf, max_bytes: u64) -> Self {
        Self {
            path,
            max_bytes: max_bytes.max(1024),
            file: None,
            written: 0,
            started: false,
        }
    }

    fn prev_path(&self) -> PathBuf {
        self.path.with_file_name(PREV_LOG_FILE_NAME)
    }

    fn ensure_open(&mut self) -> bool {
        if self.file.is_some() {
            return true;
        }
        if let Some(parent) = self.path.parent() {
            if !parent.as_os_str().is_empty() {
                let _ = fs::create_dir_all(parent);
            }
        }
        let Ok(file) = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
        else {
            return false;
        };
        self.written = file.metadata().map(|m| m.len()).unwrap_or(0);
        self.file = Some(file);
        true
    }

    fn rotate_if_needed(&mut self, incoming: u64) {
        if self.written.saturating_add(incoming) <= self.max_bytes {
            return;
        }
        if let Some(mut f) = self.file.take() {
            let _ = f.flush();
        }
        let prev = self.prev_path();
        let _ = fs::remove_file(&prev);
        let _ = fs::rename(&self.path, &prev);
        self.written = 0;
        let _ = self.ensure_open();
    }

    fn write_raw_line(&mut self, line: &str) {
        let bytes = line.as_bytes();
        if !self.ensure_open() {
            return;
        }
        self.rotate_if_needed(bytes.len() as u64);
        let Some(file) = self.file.as_mut() else {
            return;
        };
        if file.write_all(bytes).is_ok() {
            let _ = file.flush();
            self.written = self.written.saturating_add(bytes.len() as u64);
        }
    }

    fn log(&mut self, tag: &str, msg: &str) {
        if !self.started {
            self.started = true;
            let header = format!(
                "{} [diag] === Channel One v{} started (pid={}) ===\n",
                timestamp(),
                env!("CARGO_PKG_VERSION"),
                std::process::id(),
            );
            self.write_raw_line(&header);
        }
        let clean = sanitize_line(msg);
        let line = format!("{} [{}] {}\n", timestamp(), tag, clean);
        self.write_raw_line(&line);
    }
}

fn timestamp() -> String {
    Local::now().format("%Y-%m-%d %H:%M:%S%.3f").to_string()
}

fn sanitize_line(s: &str) -> String {
    let mut out = String::with_capacity(s.len().min(512));
    for c in s.chars().take(512) {
        if c == '\r' || c == '\n' || c == '\t' {
            out.push(' ');
        } else if !c.is_control() {
            out.push(c);
        }
    }
    out
}

fn candidate_paths() -> Vec<PathBuf> {
    let mut out = Vec::new();
    let settings = crate::settings::default_settings_path();
    let primary = settings.with_file_name(LOG_FILE_NAME);
    out.push(primary);
    if let Some(local) = std::env::var_os(if cfg!(windows) {
        "LOCALAPPDATA"
    } else {
        "HOME"
    }) {
        let fallback = PathBuf::from(local)
            .join(if cfg!(target_os = "macos") {
                "Library/Logs/ChannelOne"
            } else {
                "ChannelOne"
            })
            .join(LOG_FILE_NAME);
        if !out.contains(&fallback) {
            out.push(fallback);
        }
    }
    let tmp = std::env::temp_dir().join(LOG_FILE_NAME);
    if !out.contains(&tmp) {
        out.push(tmp);
    }
    out
}

fn resolve_writable_path() -> PathBuf {
    for path in candidate_paths() {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() && fs::create_dir_all(parent).is_err() {
                continue;
            }
        }
        if OpenOptions::new().create(true).append(true).open(&path).is_ok() {
            return path;
        }
    }
    PathBuf::from(LOG_FILE_NAME)
}

static LOGGER: OnceLock<Mutex<FileLogger>> = OnceLock::new();

fn global_logger() -> &'static Mutex<FileLogger> {
    LOGGER.get_or_init(|| Mutex::new(FileLogger::new(resolve_writable_path(), MAX_LOG_BYTES)))
}

pub fn log_path() -> PathBuf {
    if cfg!(test) {
        return std::env::temp_dir().join(LOG_FILE_NAME);
    }
    global_logger().lock().unwrap().path.clone()
}

pub fn log(tag: &str, msg: impl AsRef<str>) {
    if cfg!(test) {
        return;
    }
    if let Ok(mut guard) = global_logger().lock() {
        guard.log(tag, msg.as_ref());
    }
}

/// Deterministic 8-hex-char identifier safe for sharing in logs without leaking raw IDs.
pub fn short_id(raw: &str) -> String {
    if raw.is_empty() {
        return "-".into();
    }
    let digest = Sha256::digest(raw.as_bytes());
    hex::encode(&digest[..4])
}

/// Single-line safe recorder display name for readable logs.
pub fn clean_label(raw: &str) -> String {
    let clean: String = raw
        .chars()
        .filter(|c| !c.is_control() && *c != '"' && *c != '\'')
        .take(28)
        .collect();
    let trimmed = clean.trim();
    if trimmed.is_empty() {
        "-".into()
    } else {
        trimmed.to_owned()
    }
}

/// First up-to-12 bytes of a media packet in hex for Annex-B / NAL debugging.
pub fn hex_head(data: &[u8]) -> String {
    hex::encode(&data[..data.len().min(12)])
}

pub fn open_log_in_os() -> Result<PathBuf, String> {
    log("diag", "user opened debug log");
    let path = log_path();
    open_path(&path)?;
    Ok(path)
}

fn open_path(path: &Path) -> Result<(), String> {
    #[cfg(windows)]
    {
        Command::new("explorer")
            .arg(format!("/select,{}", path.display()))
            .spawn()
            .map_err(|e| format!("Could not open Explorer: {e}"))?;
        return Ok(());
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg("-R")
            .arg(path)
            .spawn()
            .map_err(|e| format!("Could not open Finder: {e}"))?;
        return Ok(());
    }
    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        let dir = path.parent().unwrap_or_else(|| Path::new("."));
        Command::new("xdg-open")
            .arg(dir)
            .spawn()
            .map_err(|e| format!("Could not open folder: {e}"))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logger_writes_and_rotates_bounded_files() {
        let dir = std::env::temp_dir().join(format!(
            "channel-diag-test-{:032x}",
            rand::random::<u128>()
        ));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join(LOG_FILE_NAME);
        let mut logger = FileLogger::new(path.clone(), 1024);
        for i in 0..16 {
            logger.log("p2pa.test", &format!("event {i} line-padding-0123456789abcdef"));
        }
        let current = fs::read_to_string(&path).unwrap();
        let prev = fs::read_to_string(dir.join(PREV_LOG_FILE_NAME)).unwrap();
        assert!(current.contains("event 15"));
        assert!(prev.contains("Channel One v"));
        assert!(current.len() as u64 <= 1024);
        assert!(prev.len() as u64 <= 1024);
        for i in 16..40 {
            logger.log("p2pa.test", &format!("event {i} line-padding-0123456789abcdef"));
        }
        let current = fs::read_to_string(&path).unwrap();
        let prev = fs::read_to_string(dir.join(PREV_LOG_FILE_NAME)).unwrap();
        assert!(current.contains("event 39"));
        assert!(current.len() as u64 <= 1024);
        assert!(prev.len() as u64 <= 1024);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn helpers_sanitize_and_hash_deterministically() {
        assert_eq!(short_id("host-123").len(), 8);
        assert_eq!(short_id("host-123"), short_id("host-123"));
        assert_ne!(short_id("host-123"), short_id("host-456"));
        assert_eq!(clean_label("NVR\nMain\t'1'"), "NVRMain1");
        assert_eq!(hex_head(&[0, 0, 0, 1, 0x67, 0x42]), "000000016742");
    }
}
