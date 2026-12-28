use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use tauri::webview::DownloadEvent;
use tauri::{AppHandle, Manager};

use crate::constants::SITE_WEBVIEW;
use crate::i18n;
use crate::settings::AppState;

static PENDING_DESTINATIONS: Mutex<Vec<(String, PathBuf)>> = Mutex::new(Vec::new());
static ACTIVE_DOWNLOADS: AtomicUsize = AtomicUsize::new(0);

/// Downloads currently in flight; idle reclaim waits until none remain.
pub fn has_active() -> bool {
    ACTIVE_DOWNLOADS.load(Ordering::SeqCst) > 0
}

/// A fresh main webview means any previous in-flight download is gone.
pub fn reset_state() {
    ACTIVE_DOWNLOADS.store(0, Ordering::SeqCst);
    if let Ok(mut pending) = PENDING_DESTINATIONS.lock() {
        pending.clear();
    }
}

pub fn handle_event(app: &AppHandle, event: DownloadEvent<'_>) -> bool {
    match event {
        DownloadEvent::Requested { url, destination } => {
            let dir = configured_dir(app).or_else(|| {
                destination
                    .parent()
                    .filter(|parent| parent.is_dir())
                    .map(|parent| parent.to_path_buf())
            });
            if let (Some(dir), Some(name)) = (
                dir,
                destination.file_name().map(|name| name.to_os_string()),
            ) {
                *destination = unique_path(&dir, &name);
            }
            remember_destination(url.as_str(), destination);
            ACTIVE_DOWNLOADS.fetch_add(1, Ordering::SeqCst);
            true
        }
        DownloadEvent::Finished {
            url,
            path,
            success,
        } => {
            let _ = ACTIVE_DOWNLOADS.try_update(Ordering::SeqCst, Ordering::SeqCst, |active| {
                Some(active.saturating_sub(1))
            });
            let tracked = take_destination(url.as_str());
            let path = path.or(tracked);
            let language = app.state::<AppState>().snapshot().language;
            let notice = if success {
                match path.as_ref() {
                    Some(path) => {
                        let name = path
                            .file_name()
                            .map(|name| name.to_string_lossy().into_owned())
                            .unwrap_or_default();
                        let folder = path
                            .parent()
                            .map(|folder| folder.display().to_string())
                            .unwrap_or_default();
                        i18n::download_done(language, &name, &folder)
                    }
                    None => i18n::download_done(language, "", ""),
                }
            } else {
                let name = url
                    .path_segments()
                    .and_then(|mut segments| segments.next_back())
                    .unwrap_or("");
                i18n::download_failed(language, name)
            };
            if let Some(webview) = app.get_webview(SITE_WEBVIEW) {
                let script = format!(
                    "window.__dscDownloadNotice && window.__dscDownloadNotice({}, {});",
                    serde_json::json!(notice),
                    serde_json::json!(language.html_lang())
                );
                let _ = webview.eval(script);
            }
            if success {
                if let Some(path) = path.as_ref() {
                    eprintln!("downloaded: {}", path.display());
                }
            } else {
                eprintln!("download failed: {url}");
            }
            true
        }
        _ => true,
    }
}

fn remember_destination(url: &str, path: &Path) {
    if let Ok(mut pending) = PENDING_DESTINATIONS.lock() {
        pending.retain(|(key, _)| key != url);
        pending.push((url.to_string(), path.to_path_buf()));
        if pending.len() > 32 {
            pending.remove(0);
        }
    }
}

fn take_destination(url: &str) -> Option<PathBuf> {
    let mut pending = PENDING_DESTINATIONS.lock().ok()?;
    let index = pending.iter().position(|(key, _)| key == url)?;
    Some(pending.remove(index).1)
}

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

/// Avoid overwriting an existing file; WebView default naming differs across platforms.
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
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0);
    match &extension {
        Some(ext) => dir.join(format!("{stem} ({stamp}).{ext}")),
        None => dir.join(format!("{stem} ({stamp})")),
    }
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
        fs::write(dir.join("report (1).pdf"), b"x").expect("seed duplicate");
        assert_eq!(
            unique_path(&dir, OsStr::new("report.pdf")),
            dir.join("report (2).pdf")
        );
        assert_eq!(unique_path(&dir, OsStr::new("notes")), dir.join("notes"));
        fs::write(dir.join("notes"), b"x").expect("seed extensionless");
        assert_eq!(
            unique_path(&dir, OsStr::new("notes")),
            dir.join("notes (1)")
        );
        let _ = fs::remove_dir_all(&dir);
    }
}
