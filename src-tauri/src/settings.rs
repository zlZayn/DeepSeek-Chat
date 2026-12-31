use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use url::Url;

use crate::constants::{DEFAULT_URL, SETTINGS_FILE};
use crate::language::Language;

const MIN_GEOMETRY_SIDE: u32 = 200;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct WindowGeometry {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub url: String,
    pub hotkey: Option<String>,
    pub autostart: bool,
    pub always_on_top: bool,
    pub download_dir: Option<String>,
    pub language: Language,
    pub window: Option<WindowGeometry>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            url: DEFAULT_URL.to_string(),
            hotkey: None,
            autostart: false,
            always_on_top: false,
            download_dir: None,
            language: Language::default(),
            window: None,
        }
    }
}

pub struct AppState {
    settings: Mutex<Settings>,
    path: PathBuf,
}

impl AppState {
    pub fn new(settings: Settings, path: PathBuf) -> Self {
        Self {
            settings: Mutex::new(settings),
            path,
        }
    }

    pub fn snapshot(&self) -> Settings {
        self.lock().clone()
    }

    pub fn update<F: FnOnce(&mut Settings)>(&self, f: F) -> Result<(), String> {
        let mut guard = self.lock();
        let mut next = guard.clone();
        f(&mut next);
        if let Err(err) = save_to(&self.path, &next) {
            crate::diag::error(format!("failed to save settings: {err}"));
            return Err("save_failed".to_string());
        }
        *guard = next;
        Ok(())
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Settings> {
        self.settings.lock().unwrap_or_else(|err| err.into_inner())
    }
}

/// Drops values that can no longer work (bad URL, collapsed geometry) while keeping the rest.
pub fn sanitize(mut settings: Settings) -> Settings {
    if validate_url(&settings.url).is_err() {
        settings.url = DEFAULT_URL.to_string();
    }
    if matches!(settings.window, Some(geometry) if geometry.width < MIN_GEOMETRY_SIDE || geometry.height < MIN_GEOMETRY_SIDE)
    {
        settings.window = None;
    }
    if let Some(dir) = settings.download_dir.as_deref() {
        let cleaned = dir.trim().trim_matches('"').trim();
        settings.download_dir =
            (!cleaned.is_empty() && Path::new(cleaned).is_absolute()).then(|| cleaned.to_string());
    }
    settings
}

pub fn clean_url(raw: &str) -> String {
    raw.trim().to_string()
}

pub fn validate_url(raw: &str) -> Result<Url, ()> {
    let parsed = Url::parse(raw.trim()).map_err(|_| ())?;
    if !matches!(parsed.scheme(), "http" | "https") || parsed.host_str().is_none() {
        return Err(());
    }
    Ok(parsed)
}

pub fn default_url() -> Url {
    Url::parse(DEFAULT_URL).expect("default URL is valid")
}

pub fn settings_path(app: &AppHandle) -> PathBuf {
    let dir = app
        .path()
        .app_config_dir()
        .unwrap_or_else(|_| PathBuf::from("."));
    dir.join(SETTINGS_FILE)
}

pub fn load_settings(app: &AppHandle) -> (Settings, PathBuf) {
    let path = settings_path(app);
    let settings = match fs::read_to_string(&path) {
        Ok(contents) => {
            match serde_json::from_str::<Settings>(contents.trim_start_matches('\u{feff}')) {
                Ok(parsed) => parsed,
                Err(err) => {
                    crate::diag::error(format!(
                        "failed to parse settings {}: {err}",
                        path.display()
                    ));
                    if let Err(copy_err) = fs::copy(&path, path.with_extension("json.bak")) {
                        crate::diag::error(format!(
                            "failed to back up settings {}: {copy_err}",
                            path.display()
                        ));
                    }
                    Settings::default()
                }
            }
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Settings::default(),
        Err(err) => {
            crate::diag::error(format!("failed to read settings {}: {err}", path.display()));
            Settings::default()
        }
    };
    (sanitize(settings), path)
}

pub fn save_to(path: &Path, settings: &Settings) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(settings)
        .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(label: &str) -> PathBuf {
        let mut dir = std::env::temp_dir();
        dir.push(format!(
            "dsc-settings-{label}-{}-{}",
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
    fn validates_urls() {
        assert!(validate_url("https://chat.deepseek.com").is_ok());
        assert!(validate_url(" http://example.com/path ").is_ok());
        assert!(validate_url("chat.deepseek.com").is_err());
        assert!(validate_url("file:///C:/Windows").is_err());
        assert!(validate_url("javascript:alert(1)").is_err());
    }

    #[test]
    fn tolerates_unknown_language() {
        let parsed: Settings =
            serde_json::from_str(r#"{"url":"https://example.com","language":"xx"}"#).unwrap();
        assert_eq!(parsed.language, Language::default());
        assert_eq!(parsed.language.html_lang(), Language::default().html_lang());
        assert!(parsed.download_dir.is_none());
    }

    #[test]
    fn round_trips_traditional_language_settings() {
        for (raw, expected) in [("zh-tw", Language::ZhTw), ("zh-hk", Language::ZhHk)] {
            let parsed: Settings =
                serde_json::from_str(&format!(r#"{{"language":"{raw}"}}"#)).unwrap();
            assert_eq!(parsed.language, expected);
            let settings = Settings {
                language: expected,
                ..Settings::default()
            };
            let saved = serde_json::to_string(&settings).unwrap();
            assert!(saved.contains(&format!(r#""language":"{raw}""#)));
            let reloaded: Settings = serde_json::from_str(&saved).unwrap();
            assert_eq!(reloaded.language, expected);
        }
    }

    #[test]
    fn settings_page_defers_language_options_to_backend() {
        let html = include_str!("../../src/settings/index.html");
        assert!(html.contains("<template id=\"languageOptionTemplate\">"));
        assert!(!html.contains("data-lang=\""));
        assert!(html.contains("<span id=\"languageValue\">简体中文</span>"));
    }

    #[test]
    fn sanitize_repairs_url_and_geometry() {
        let broken = Settings {
            url: "not a url".into(),
            window: Some(WindowGeometry {
                x: 0,
                y: 0,
                width: 10,
                height: 10,
            }),
            ..Settings::default()
        };
        let fixed = sanitize(broken);
        assert_eq!(fixed.url, DEFAULT_URL);
        assert!(fixed.window.is_none());
    }

    #[test]
    fn sanitize_cleans_download_dir() {
        let relative = Settings {
            download_dir: Some("  \"relative\\path\" ".into()),
            ..Settings::default()
        };
        assert!(sanitize(relative).download_dir.is_none());

        let absolute = std::env::temp_dir().to_string_lossy().into_owned();
        let kept = sanitize(Settings {
            download_dir: Some(format!(" \"{absolute}\" ")),
            ..Settings::default()
        });
        assert_eq!(kept.download_dir.as_deref(), Some(absolute.as_str()));
    }

    #[test]
    fn update_persists_settings() {
        let dir = temp_dir("update");
        let path = dir.join("settings.json");
        let state = AppState::new(Settings::default(), path.clone());

        state
            .update(|settings| settings.url = "https://example.com/chat".to_string())
            .unwrap();

        assert_eq!(state.snapshot().url, "https://example.com/chat");
        let saved: Settings =
            serde_json::from_str(&fs::read_to_string(&path).expect("saved settings")).unwrap();
        assert_eq!(saved.url, "https://example.com/chat");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn failed_save_keeps_memory_unchanged() {
        let dir = temp_dir("failure");
        let blocker = dir.join("not-a-directory");
        fs::write(&blocker, b"x").expect("blocker file");
        let path = blocker.join("settings.json");
        let state = AppState::new(Settings::default(), path);
        let original = state.snapshot().url;

        let error = state
            .update(|settings| settings.url = "https://example.com".to_string())
            .unwrap_err();

        assert_eq!(error, "save_failed");
        assert_eq!(state.snapshot().url, original);
        let _ = fs::remove_dir_all(&dir);
    }
}
