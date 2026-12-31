use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Manager};

const LOG_FILE_NAME: &str = "deepseek-chat.log";
const MAX_LOG_BYTES: u64 = 1024 * 1024;

static LOG_PATH: OnceLock<PathBuf> = OnceLock::new();
static LOG_LOCK: Mutex<()> = Mutex::new(());

/// Configure the file log once during app setup.
pub fn init(app: &AppHandle) {
    let dir = app
        .path()
        .app_log_dir()
        .or_else(|_| app.path().app_config_dir())
        .unwrap_or_else(|_| PathBuf::from("."));
    let _ = fs::create_dir_all(&dir);
    let _ = LOG_PATH.set(dir.join(LOG_FILE_NAME));
}

fn format_line(level: &str, message: &str) -> String {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    format!("[{timestamp}] {level} {message}\n")
}

fn append(level: &str, message: &str) {
    let line = format_line(level, message);
    eprint!("{line}");
    let Some(path) = LOG_PATH.get() else {
        return;
    };
    let _guard = LOG_LOCK.lock().unwrap_or_else(|err| err.into_inner());
    write_line(path, &line);
}

fn write_line(path: &Path, line: &str) {
    if fs::metadata(path)
        .map(|meta| meta.len() >= MAX_LOG_BYTES)
        .unwrap_or(false)
    {
        let backup = path.with_extension("log.old");
        let _ = fs::remove_file(&backup);
        let _ = fs::rename(path, backup);
    }
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = file.write_all(line.as_bytes());
    }
}

pub fn info(message: impl AsRef<str>) {
    append("INFO", message.as_ref());
}

pub fn error(message: impl AsRef<str>) {
    append("ERROR", message.as_ref());
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir() -> PathBuf {
        let mut dir = std::env::temp_dir();
        dir.push(format!(
            "dsc-diag-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    #[test]
    fn formats_timestamped_error_lines() {
        let line = format_line("ERROR", "boom");
        assert!(line.starts_with('['));
        assert!(line.ends_with(" ERROR boom\n"));
    }

    #[test]
    fn rotates_log_when_size_limit_is_reached() {
        let dir = temp_dir();
        let path = dir.join(LOG_FILE_NAME);
        fs::write(&path, vec![b'x'; MAX_LOG_BYTES as usize]).expect("seed log");

        write_line(&path, "next\n");

        let backup = path.with_extension("log.old");
        assert_eq!(fs::metadata(&backup).expect("backup").len(), MAX_LOG_BYTES);
        assert_eq!(fs::read_to_string(&path).expect("new log"), "next\n");
        let _ = fs::remove_dir_all(&dir);
    }
}
