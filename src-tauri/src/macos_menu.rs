use tauri::menu::{
    AboutMetadata, Menu, MenuItem, PredefinedMenuItem as Predefined, Submenu,
};
use tauri::{AppHandle, Manager};

use crate::constants::{APP_NAME, MAC_MENU_HIDE, MAC_MENU_MINIMIZE, MAC_MENU_SETTINGS};
use crate::{i18n, settings::AppState};

/// Install the standard macOS menu while keeping shell actions localized.
pub fn install(app: &AppHandle) -> tauri::Result<()> {
    let language = app.state::<AppState>().snapshot().language;
    let labels = i18n::labels(language);
    let settings = MenuItem::with_id(
        app,
        MAC_MENU_SETTINGS,
        labels.settings_menu,
        true,
        Some("Command+,"),
    )?;
    let hide = MenuItem::with_id(
        app,
        MAC_MENU_HIDE,
        labels.hide_window,
        true,
        Some("Command+W"),
    )?;
    let minimize = MenuItem::with_id(
        app,
        MAC_MENU_MINIMIZE,
        labels.minimize,
        true,
        Some("Command+M"),
    )?;

    let app_menu = Submenu::with_items(
        app,
        APP_NAME,
        true,
        &[
            &Predefined::about(app, None, None::<AboutMetadata>)?,
            &Predefined::separator(app)?,
            &settings,
            &Predefined::separator(app)?,
            &Predefined::services(app, None)?,
            &Predefined::separator(app)?,
            &Predefined::hide(app, None)?,
            &Predefined::hide_others(app, None)?,
            &Predefined::show_all(app, None)?,
            &Predefined::separator(app)?,
            &Predefined::quit(app, None)?,
        ],
    )?;
    let edit = Submenu::with_items(
        app,
        "Edit",
        true,
        &[
            &Predefined::undo(app, None)?,
            &Predefined::redo(app, None)?,
            &Predefined::separator(app)?,
            &Predefined::cut(app, None)?,
            &Predefined::copy(app, None)?,
            &Predefined::paste(app, None)?,
            &Predefined::select_all(app, None)?,
        ],
    )?;
    let view = Submenu::with_items(
        app,
        "View",
        true,
        &[&Predefined::fullscreen(app, None)?],
    )?;
    let window = Submenu::with_items(
        app,
        "Window",
        true,
        &[
            &minimize,
            &Predefined::maximize(app, None)?,
            &Predefined::separator(app)?,
            &hide,
        ],
    )?;
    let menu = Menu::with_items(app, &[&app_menu, &edit, &view, &window])?;
    let _ = app.set_menu(menu)?;
    Ok(())
}

/// Menu key equivalents would swallow Cmd+Q/W/... while recording a shortcut.
pub fn set_recording(app: &AppHandle, active: bool) {
    if active {
        let _ = app.remove_menu();
    } else if let Err(err) = install(app) {
        eprintln!("failed to restore macOS menu: {err}");
    }
}

/// Restore the menu if recording was abandoned without a stop signal.
pub fn ensure_installed(app: &AppHandle) {
    if app.menu().is_none() {
        if let Err(err) = install(app) {
            eprintln!("failed to restore macOS menu: {err}");
        }
    }
}
