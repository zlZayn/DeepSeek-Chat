use tauri::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem};
use tauri::tray::TrayIconBuilder;
#[cfg(not(target_os = "macos"))]
use tauri::tray::{MouseButton, MouseButtonState, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

use crate::commands;
use crate::constants::{APP_NAME, TRAY_ID};
use crate::i18n;
use crate::settings::AppState;
use crate::{settings_window, window};

const MENU_TOGGLE: &str = "toggle";
const MENU_SETTINGS: &str = "settings";
const MENU_PIN: &str = "pin";
const MENU_AUTOSTART: &str = "autostart";
const MENU_QUIT: &str = "quit";

fn build_menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let settings = app.state::<AppState>().snapshot();
    let labels = i18n::labels(settings.language);
    let visible = window::main_window(app)
        .map(|win| win.is_visible().unwrap_or(false) && !win.is_minimized().unwrap_or(false))
        .unwrap_or(false);
    let toggle_label = if visible {
        labels.hide_window
    } else {
        labels.open_window
    };

    let toggle = MenuItem::with_id(app, MENU_TOGGLE, toggle_label, true, None::<&str>)?;
    let settings_item =
        MenuItem::with_id(app, MENU_SETTINGS, labels.settings_menu, true, None::<&str>)?;
    let pin_item = CheckMenuItem::with_id(
        app,
        MENU_PIN,
        labels.always_on_top,
        true,
        settings.always_on_top,
        None::<&str>,
    )?;
    let autostart_item = CheckMenuItem::with_id(
        app,
        MENU_AUTOSTART,
        labels.autostart,
        true,
        settings.autostart,
        None::<&str>,
    )?;
    let quit_item = MenuItem::with_id(app, MENU_QUIT, labels.quit, true, None::<&str>)?;

    Menu::with_items(
        app,
        &[
            &toggle,
            &settings_item,
            &pin_item,
            &autostart_item,
            &quit_item,
        ],
    )
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let menu = build_menu(app)?;
    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip(APP_NAME)
        .menu(&menu)
        .show_menu_on_left_click(cfg!(target_os = "macos"))
        .on_menu_event(on_menu_event)
        .on_tray_icon_event(|tray, event| {
            #[cfg(not(target_os = "macos"))]
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                window::toggle_from_tray(tray.app_handle());
            }
            #[cfg(target_os = "macos")]
            let _ = (tray, event);
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

pub fn refresh(app: &AppHandle) {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        if let Ok(menu) = build_menu(app) {
            if let Err(err) = tray.set_menu(Some(menu)) {
                crate::diag::error(format!("failed to refresh tray menu: {err}"));
            }
        }
    }
}

fn on_menu_event(app: &AppHandle, event: MenuEvent) {
    match event.id().as_ref() {
        MENU_TOGGLE => window::toggle_from_tray(app),
        MENU_SETTINGS => settings_window::toggle(app),
        MENU_PIN => window::toggle_pin(app),
        MENU_AUTOSTART => {
            let enabled = !app.state::<AppState>().snapshot().autostart;
            if let Err(err) = commands::apply_autostart(app, enabled) {
                crate::diag::error(format!("failed to toggle autostart: {err}"));
            }
        }
        MENU_QUIT => {
            window::save_geometry(app);
            app.exit(0);
        }
        _ => {}
    }
}
