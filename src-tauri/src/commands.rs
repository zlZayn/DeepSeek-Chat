use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_autostart::ManagerExt;

use crate::constants::DEFAULT_URL;
use crate::hotkey;
use crate::i18n::{self, Labels};
use crate::settings::{clean_url, default_url, validate_url, AppState, Language};
use crate::{settings_window, tray, window};

const ERR_INVALID_URL: &str = "invalid_url";
const ERR_INVALID_LANGUAGE: &str = "invalid_language";

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsDto {
    pub url: String,
    pub default_url: String,
    pub hotkey: Option<String>,
    pub autostart: bool,
    pub language: Language,
    pub labels: Labels,
    pub dark: bool,
    pub version: String,
}

fn dto(app: &AppHandle, state: &AppState) -> SettingsDto {
    let settings = state.snapshot();
    SettingsDto {
        url: settings.url,
        default_url: DEFAULT_URL.to_string(),
        hotkey: settings.hotkey,
        autostart: settings.autostart,
        language: settings.language,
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
    state.update(|settings| settings.hotkey = next);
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
            app.state::<AppState>()
                .update(|settings| settings.autostart = enabled);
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
    state.update(|settings| settings.language = language);
    tray::refresh(&app);
    window::sync_shell_state(&app);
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
    state.update(|settings| settings.url = cleaned);
    window::navigate(&app, parsed).map_err(|err| err.to_string())?;
    Ok(dto(&app, &state))
}

#[tauri::command]
pub fn fit_settings_window(app: AppHandle, height: f64, scale: f64) -> Result<(), String> {
    settings_window::fit(&app, height, scale)
}

#[tauri::command]
pub fn hide_settings(app: AppHandle) {
    settings_window::hide(&app);
}

#[tauri::command]
pub fn reset_settings(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<SettingsDto, String> {
    hotkey::unregister(&app, state.snapshot().hotkey.as_deref());
    let _ = app.autolaunch().disable();

    let url = default_url();
    let url_string = url.to_string();
    state.update(|settings| {
        settings.url = url_string;
        settings.hotkey = None;
        settings.autostart = false;
        settings.always_on_top = false;
    });

    window::set_always_on_top(&app, false);
    window::sync_shell_state(&app);
    let _ = window::navigate(&app, url);
    tray::refresh(&app);
    Ok(dto(&app, &state))
}
