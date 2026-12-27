use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Deserializer, Serialize};
use tauri::{AppHandle, Manager};
use url::Url;

use crate::constants::{DEFAULT_URL, SETTINGS_FILE};

const MIN_GEOMETRY_SIDE: u32 = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    Zh,
    En,
    Ja,
    Ko,
    Es,
    Fr,
    De,
    Ru,
    Pt,
    It,
}

impl Language {
    #[cfg(test)]
    pub const ALL: [Self; 10] = [
        Self::Zh,
        Self::En,
        Self::Ja,
        Self::Ko,
        Self::Es,
        Self::Fr,
        Self::De,
        Self::Ru,
        Self::Pt,
        Self::It,
    ];

    pub fn parse(code: &str) -> Option<Self> {
        let normalized = code.trim().to_lowercase();
        let primary = normalized.split(['-', '_']).next().unwrap_or("");
        match primary {
            "zh" => Some(Self::Zh),
            "en" => Some(Self::En),
            "ja" => Some(Self::Ja),
            "ko" => Some(Self::Ko),
            "es" => Some(Self::Es),
            "fr" => Some(Self::Fr),
            "de" => Some(Self::De),
            "ru" => Some(Self::Ru),
            "pt" => Some(Self::Pt),
            "it" => Some(Self::It),
            _ => None,
        }
    }

    pub fn html_lang(self) -> &'static str {
        match self {
            Self::Zh => "zh-CN",
            Self::En => "en",
            Self::Ja => "ja",
            Self::Ko => "ko",
            Self::Es => "es",
            Self::Fr => "fr",
            Self::De => "de",
            Self::Ru => "ru",
            Self::Pt => "pt-BR",
            Self::It => "it",
        }
    }
}

impl Default for Language {
    fn default() -> Self {
        sys_locale::get_locale()
            .and_then(|locale| Self::parse(&locale))
            .unwrap_or(Self::En)
    }
}

fn deserialize_language<'de, D>(deserializer: D) -> Result<Language, D::Error>
where
    D: Deserializer<'de>,
{
    let raw = String::deserialize(deserializer)?;
    Ok(Language::parse(&raw).unwrap_or_default())
}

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
    #[serde(deserialize_with = "deserialize_language")]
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

    pub fn update<F: FnOnce(&mut Settings)>(&self, f: F) {
        let mut guard = self.lock();
        f(&mut guard);
        if let Err(err) = save_to(&self.path, &guard) {
            eprintln!("failed to save settings: {err}");
        }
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
        settings.download_dir = (!cleaned.is_empty() && Path::new(cleaned).is_absolute())
            .then(|| cleaned.to_string());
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
        Ok(contents) => match serde_json::from_str::<Settings>(contents.trim_start_matches('\u{feff}')) {
            Ok(parsed) => parsed,
            Err(_) => {
                let _ = fs::copy(&path, path.with_extension("json.bak"));
                Settings::default()
            }
        },
        Err(_) => Settings::default(),
    };
    (sanitize(settings), path)
}

pub fn save_to(path: &Path, settings: &Settings) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(settings).unwrap_or_else(|_| "{}".to_string());
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn parses_supported_languages() {
        let cases = [
            ("zh", Language::Zh, "zh-CN"),
            ("en", Language::En, "en"),
            ("ja", Language::Ja, "ja"),
            ("ko", Language::Ko, "ko"),
            ("es", Language::Es, "es"),
            ("fr", Language::Fr, "fr"),
            ("de", Language::De, "de"),
            ("ru", Language::Ru, "ru"),
            ("pt", Language::Pt, "pt-BR"),
            ("it", Language::It, "it"),
        ];
        assert_eq!(Language::ALL.len(), cases.len());
        for (code, language, html) in cases {
            assert_eq!(Language::parse(code), Some(language));
            assert_eq!(language.html_lang(), html);
            assert_eq!(serde_json::to_value(language).unwrap(), code);
        }
        assert_eq!(Language::parse("EN"), Some(Language::En));
        assert_eq!(Language::parse("zh-CN"), Some(Language::Zh));
        assert_eq!(Language::parse("pt_BR"), Some(Language::Pt));
        assert_eq!(Language::parse("ru-RU"), Some(Language::Ru));
    }

    #[test]
    fn settings_page_lists_all_languages() {
        let html = include_str!("../../src/settings/index.html");
        for language in Language::ALL {
            let code = serde_json::to_value(language).unwrap();
            let code = code.as_str().unwrap();
            assert!(
                html.contains(&format!("data-lang=\"{code}\" lang=\"{}\"", language.html_lang())),
                "missing {code} in settings page"
            );
        }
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
}
