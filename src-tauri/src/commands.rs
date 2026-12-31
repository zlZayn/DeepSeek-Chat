use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_autostart::ManagerExt;

use crate::constants::DEFAULT_URL;
use crate::hotkey;
use crate::i18n::{self, Labels};
use crate::language::Language;
use crate::settings::{clean_url, default_url, validate_url, AppState};
use crate::{downloads, settings_window, tray, window};

const ERR_INVALID_URL: &str = "invalid_url";
const ERR_INVALID_LANGUAGE: &str = "invalid_language";
const ERR_INVALID_DOWNLOAD_DIR: &str = "download_dir_invalid";

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LanguageOption {
    pub code: &'static str,
    pub html_lang: &'static str,
    pub name: &'static str,
}

fn language_options() -> Vec<LanguageOption> {
    Language::ALL
        .iter()
        .map(|language| LanguageOption {
            code: language.code(),
            html_lang: language.html_lang(),
            name: i18n::native_name(*language),
        })
        .collect()
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsDto {
    pub url: String,
    pub default_url: String,
    pub download_dir: Option<String>,
    pub default_download_dir: String,
    pub hotkey: Option<String>,
    pub autostart: bool,
    pub language: Language,
    pub languages: Vec<LanguageOption>,
    pub html_lang: String,
    pub platform: String,
    pub labels: Labels,
    pub dark: bool,
    pub version: String,
}

fn dto(app: &AppHandle, state: &AppState) -> SettingsDto {
    let settings = state.snapshot();
    let default_download_dir = app
        .path()
        .download_dir()
        .map(|dir| dir.to_string_lossy().into_owned())
        .unwrap_or_default();
    SettingsDto {
        url: settings.url,
        default_url: DEFAULT_URL.to_string(),
        download_dir: settings.download_dir,
        default_download_dir,
        hotkey: settings.hotkey,
        autostart: settings.autostart,
        language: settings.language,
        languages: language_options(),
        html_lang: settings.language.html_lang().to_string(),
        platform: std::env::consts::OS.to_string(),
        labels: i18n::labels(settings.language).clone(),
        dark: window::current_dark(),
        version: app.package_info().version.to_string(),
    }
}

#[tauri::command]
pub fn get_settings(app: AppHandle, state: State<'_, AppState>) -> SettingsDto {
    dto(&app, &state)
}

#[tauri::command]
pub fn set_hotkey(
    app: AppHandle,
    state: State<'_, AppState>,
    accelerator: Option<String>,
) -> Result<SettingsDto, String> {
    let next = accelerator
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    let previous = state.snapshot().hotkey;
    hotkey::replace(&app, previous.as_deref(), next.as_deref())
        .map_err(|err| err.code().to_string())?;
    if let Err(err) = state.update(|settings| settings.hotkey = next.clone()) {
        if let Err(rollback) = hotkey::replace(&app, next.as_deref(), previous.as_deref()) {
            crate::diag::error(format!("failed to roll back shortcut: {}", rollback.code()));
        }
        return Err(err);
    }
    Ok(dto(&app, &state))
}

pub fn apply_autostart(app: &AppHandle, enabled: bool) -> Result<(), String> {
    let manager = app.autolaunch();
    let result = if enabled {
        manager.enable()
    } else {
        manager.disable()
    };
    match result {
        Ok(()) => {
            if let Err(err) = app
                .state::<AppState>()
                .update(|settings| settings.autostart = enabled)
            {
                let rollback = if enabled {
                    manager.disable()
                } else {
                    manager.enable()
                };
                if let Err(rollback) = rollback {
                    crate::diag::error(format!("failed to roll back autostart: {rollback}"));
                }
                tray::refresh(app);
                return Err(err);
            }
            tray::refresh(app);
            Ok(())
        }
        Err(err) => {
            tray::refresh(app);
            Err(err.to_string())
        }
    }
}

#[tauri::command]
pub fn set_autostart(
    app: AppHandle,
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<SettingsDto, String> {
    apply_autostart(&app, enabled)?;
    Ok(dto(&app, &state))
}

#[tauri::command]
pub fn set_language(
    app: AppHandle,
    state: State<'_, AppState>,
    language: String,
) -> Result<SettingsDto, String> {
    let language = Language::parse(&language).ok_or_else(|| ERR_INVALID_LANGUAGE.to_string())?;
    state.update(|settings| settings.language = language)?;
    tray::refresh(&app);
    window::sync_shell_state(&app);
    crate::downloads::sync_overlay_language(&app, language);
    #[cfg(target_os = "macos")]
    if let Err(err) = crate::macos_menu::install(&app) {
        crate::diag::error(format!("failed to refresh macOS menu: {err}"));
    }
    Ok(dto(&app, &state))
}

#[tauri::command]
pub fn set_url(
    app: AppHandle,
    state: State<'_, AppState>,
    url: String,
) -> Result<SettingsDto, String> {
    let cleaned = clean_url(&url);
    let parsed = validate_url(&cleaned).map_err(|_| ERR_INVALID_URL.to_string())?;
    let previous = state.snapshot().url;
    state.update(|settings| settings.url = cleaned)?;
    if let Err(err) = window::navigate(&app, parsed) {
        if let Err(rollback) = state.update(|settings| settings.url = previous) {
            crate::diag::error(format!("failed to roll back URL setting: {rollback}"));
        }
        return Err(err.to_string());
    }
    Ok(dto(&app, &state))
}

#[tauri::command]
pub async fn set_download_dir(
    app: AppHandle,
    state: State<'_, AppState>,
    path: Option<String>,
) -> Result<SettingsDto, String> {
    let value = match path
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
    {
        Some(raw) => Some(
            downloads::validate_dir(&raw)
                .map_err(|_| ERR_INVALID_DOWNLOAD_DIR.to_string())?
                .to_string_lossy()
                .into_owned(),
        ),
        None => None,
    };
    state.update(|settings| settings.download_dir = value)?;
    window::sync_shell_state(&app);
    Ok(dto(&app, &state))
}

#[tauri::command]
pub fn resize_download_overlay(
    webview: tauri::Webview,
    app: AppHandle,
    height: f64,
    dpr: f64,
) -> Result<(), String> {
    if webview.label() != crate::constants::DOWNLOADS_WEBVIEW {
        return Err("unauthorized".into());
    }
    crate::downloads::resize_overlay(&app, height, dpr);
    Ok(())
}

#[tauri::command]
pub fn download_overlay_ready(webview: tauri::Webview, app: AppHandle) -> Result<(), String> {
    if webview.label() != crate::constants::DOWNLOADS_WEBVIEW {
        return Err("unauthorized".into());
    }
    crate::downloads::overlay_ready(&app);
    Ok(())
}

#[tauri::command]
pub async fn pick_download_dir(
    app: AppHandle,
    window: tauri::WebviewWindow,
) -> Result<Option<String>, String> {
    let _guard =
        settings_window::DialogGuard::acquire(&app).ok_or_else(|| "dialog_busy".to_string())?;
    let title = i18n::labels(app.state::<AppState>().snapshot().language).download_dir_choose;
    let selected = rfd::AsyncFileDialog::new()
        .set_title(title)
        .set_parent(&window)
        .pick_folder()
        .await
        .map(|handle| handle.path().to_string_lossy().into_owned());
    Ok(selected)
}

#[tauri::command]
pub fn fit_settings_window(app: AppHandle, height: f64) -> Result<(), String> {
    settings_window::fit(&app, height)
}

#[tauri::command]
pub fn hide_settings(app: AppHandle) {
    settings_window::hide(&app);
}

#[tauri::command]
pub fn set_shortcut_recording(app: AppHandle, active: bool) {
    hotkey::set_recording(&app, active);
    #[cfg(target_os = "macos")]
    crate::macos_menu::set_recording(&app, active);
    #[cfg(not(target_os = "macos"))]
    let _ = (app, active);
}

#[tauri::command]
pub fn reset_settings(app: AppHandle, state: State<'_, AppState>) -> Result<SettingsDto, String> {
    let previous_hotkey = state.snapshot().hotkey;
    let url = default_url();
    let url_string = url.to_string();
    state.update(|settings| {
        settings.url = url_string;
        settings.hotkey = None;
        settings.autostart = false;
        settings.always_on_top = false;
        settings.download_dir = None;
    })?;

    hotkey::unregister(&app, previous_hotkey.as_deref());
    if let Err(err) = app.autolaunch().disable() {
        crate::diag::error(format!("failed to disable autostart: {err}"));
    }
    window::set_always_on_top(&app, false);
    window::sync_shell_state(&app);
    if let Err(err) = window::navigate(&app, url) {
        crate::diag::error(format!("failed to navigate after reset: {err}"));
    }
    tray::refresh(&app);
    Ok(dto(&app, &state))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_dto_serializes_contract() {
        let dto = SettingsDto {
            url: "https://chat.deepseek.com".into(),
            default_url: DEFAULT_URL.into(),
            download_dir: Some("C:\\Downloads".into()),
            default_download_dir: "C:\\Users\\me\\Downloads".into(),
            hotkey: None,
            autostart: false,
            language: Language::Zh,
            languages: language_options(),
            html_lang: "zh-CN".into(),
            platform: std::env::consts::OS.into(),
            labels: i18n::labels(Language::Zh).clone(),
            dark: false,
            version: "1.2.0".into(),
        };
        let value = serde_json::to_value(&dto).unwrap();
        assert_eq!(value["downloadDir"], "C:\\Downloads");
        assert_eq!(value["defaultDownloadDir"], "C:\\Users\\me\\Downloads");
        assert!(value.get("download_dir").is_none());
        assert!(value["labels"]["downloadDir"].is_string());
        assert!(value["labels"]["downloadDirChoose"].is_string());
        assert_eq!(value["languages"][0]["code"], "zh");
        assert_eq!(value["languages"][0]["name"], "简体中文");
        assert_eq!(value["languages"][1]["htmlLang"], "zh-TW");
        assert_eq!(value["htmlLang"], "zh-CN");
        assert_eq!(value["platform"], std::env::consts::OS);
    }

    #[test]
    fn language_options_expose_order_and_names() {
        let options = language_options();
        let codes: Vec<&str> = options.iter().map(|option| option.code).collect();
        assert_eq!(
            codes,
            ["zh", "zh-tw", "zh-hk", "en", "es", "ja", "ko", "fr", "de", "ru", "pt", "it"]
        );
        let names: Vec<&str> = options.iter().map(|option| option.name).collect();
        assert_eq!(
            names,
            [
                "简体中文",
                "繁體中文（中國台灣）",
                "繁體中文（中國香港）",
                "English",
                "Español",
                "日本語",
                "한국어",
                "Français",
                "Deutsch",
                "Русский",
                "Português",
                "Italiano"
            ]
        );
        let html: Vec<&str> = options.iter().map(|option| option.html_lang).collect();
        assert_eq!(
            html,
            ["zh-CN", "zh-TW", "zh-HK", "en", "es", "ja", "ko", "fr", "de", "ru", "pt-BR", "it"]
        );
    }
}
