use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use tauri::{AppHandle, Manager};

use crate::settings::AppState;

/// Directory chosen in settings, if it is still usable; otherwise `None`
/// leaves WebView2's default destination untouched.
pub fn configured_dir(app: &AppHandle) -> Option<PathBuf> {
    let raw = app.state::<AppState>().snapshot().download_dir?;
    let dir = PathBuf::from(raw);
    if !dir.is_absolute() {
        return None;
    }
    if fs::create_dir_all(&dir).is_ok() && dir.is_dir() {
        Some(dir)
    } else {
        None
    }
}

/// Accept an absolute directory path, create it, and confirm it is writable.
pub fn validate_dir(raw: &str) -> Result<PathBuf, ()> {
    let cleaned = raw.trim().trim_matches('"').trim();
    let dir = PathBuf::from(cleaned);
    if cleaned.is_empty() || !dir.is_absolute() {
        return Err(());
    }
    fs::create_dir_all(&dir).map_err(|_| ())?;
    if !dir.is_dir() {
        return Err(());
    }
    let probe = dir.join(format!(".dsc-write-probe-{}", std::process::id()));
    fs::write(&probe, []).map_err(|_| ())?;
    let _ = fs::remove_file(&probe);
    Ok(dir)
}

/// Avoid overwriting an existing file; WebView2 replaces it by default.
pub fn unique_path(dir: &Path, file_name: &OsStr) -> PathBuf {
    let first = dir.join(file_name);
    if !first.exists() {
        return first;
    }
    let name = Path::new(file_name);
    let stem = name.file_stem().unwrap_or(name.as_os_str()).to_string_lossy();
    let extension = name.extension().map(|ext| ext.to_string_lossy());
    for index in 1..10_000u32 {
        let candidate = match &extension {
            Some(ext) => dir.join(format!("{stem} ({index}).{ext}")),
            None => dir.join(format!("{stem} ({index})")),
        };
        if !candidate.exists() {
            return candidate;
        }
    }
    first
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(label: &str) -> PathBuf {
        let mut dir = std::env::temp_dir();
        dir.push(format!(
            "dsc-{label}-{}-{}",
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
    fn validates_absolute_writable_dirs() {
        let dir = temp_dir("validate");
        let raw = format!(" \"{}\" ", dir.display());
        assert!(validate_dir(&raw).is_ok());
        assert!(validate_dir("relative\\path").is_err());
        assert!(validate_dir("").is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn names_duplicate_downloads() {
        let dir = temp_dir("unique");
        fs::write(dir.join("report.pdf"), b"x").expect("seed file");
        assert_eq!(
            unique_path(&dir, OsStr::new("report.pdf")),
            dir.join("report (1).pdf")
        );
        assert_eq!(unique_path(&dir, OsStr::new("notes")), dir.join("notes"));
        let _ = fs::remove_dir_all(&dir);
    }
}
