use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tauri::webview::{NewWindowResponse, PageLoadEvent};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};
use url::Url;

use crate::constants::{APP_NAME, DEFAULT_HEIGHT, DEFAULT_WIDTH, MAIN_WINDOW, MIN_HEIGHT, MIN_WIDTH};
use crate::settings::{default_url, validate_url, AppState};
use crate::{geometry, injected, navigation, settings_window, tray};

static LAST_MAXIMIZED: AtomicBool = AtomicBool::new(false);
static CURRENT_DARK: AtomicBool = AtomicBool::new(false);
const FOCUS_DELAY_MS: u64 = 120;

pub fn current_dark() -> bool {
    CURRENT_DARK.load(Ordering::SeqCst)
}

/// The target site is the single source of truth for light/dark appearance.
pub fn apply_theme(app: &AppHandle, dark: bool) {
    if CURRENT_DARK.swap(dark, Ordering::SeqCst) != dark {
        sync_shell_state(app);
        settings_window::sync_theme(app);
    }
}

pub fn main_window(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window(MAIN_WINDOW)
}

pub fn create_main_window(app: &AppHandle, show: bool) -> tauri::Result<WebviewWindow> {
    let settings = app.state::<AppState>().snapshot();
    let url = validate_url(&settings.url).unwrap_or_else(|_| default_url());

    let nav_app = app.clone();
    let win = WebviewWindowBuilder::new(app, MAIN_WINDOW, WebviewUrl::External(url))
        .title(APP_NAME)
        .inner_size(DEFAULT_WIDTH, DEFAULT_HEIGHT)
        .min_inner_size(MIN_WIDTH as f64, MIN_HEIGHT as f64)
        .resizable(true)
        .decorations(false)
        .shadow(true)
        .visible(false)
        .zoom_hotkeys_enabled(true)
        .disable_drag_drop_handler()
        .initialization_script(injected::initialization_script(
            settings.always_on_top,
            false,
            settings.language,
            current_dark(),
        ))
        .on_navigation(move |url| navigation::handle(&nav_app, url))
        .on_new_window(|url, _| {
            navigation::open_in_system_browser(&url);
            NewWindowResponse::Deny
        })
        .on_page_load(|webview, payload| {
            if matches!(payload.event(), PageLoadEvent::Finished) {
                sync_shell_state(webview.app_handle());
            }
        })
        .build()?;

    let event_app = app.clone();
    win.on_window_event(move |event| match event {
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            hide(&event_app);
        }
        WindowEvent::Resized(_) => sync_maximized_state(&event_app),
        _ => {}
    });

    let _ = win.set_always_on_top(settings.always_on_top);
    settings
        .window
        .map_or_else(|| geometry::initial(app), |saved| geometry::clamp(app, saved))
        .apply(&win);

    if show {
        let _ = win.show();
        let _ = win.set_focus();
    }
    Ok(win)
}

pub fn reveal(win: &WebviewWindow) {
    let _ = win.unminimize();
    let _ = win.show();
    let _ = win.set_focus();
}

pub fn show(app: &AppHandle) {
    let Some(win) = main_window(app) else {
        return;
    };
    geometry::clamp_visible(app, &win);
    reveal(&win);
    focus_composer(&win);
    tray::refresh(app);
}

/// Focus the chat composer after the window is active so typing works immediately.
fn focus_composer(win: &WebviewWindow) {
    let win = win.clone();
    let script = injected::focus_composer_script();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(FOCUS_DELAY_MS));
        let _ = win.eval(script);
    });
}

pub fn hide(app: &AppHandle) {
    let Some(win) = main_window(app) else {
        return;
    };
    save_geometry(app);
    let _ = win.hide();
    tray::refresh(app);
}

pub fn save_geometry(app: &AppHandle) {
    let Some(win) = main_window(app) else {
        return;
    };
    if let Some(saved) = geometry::capture(&win) {
        app.state::<AppState>()
            .update(|settings| settings.window = Some(saved));
    }
}

/// The tray icon steals focus when clicked, so rely on visibility only.
pub fn toggle_from_tray(app: &AppHandle) {
    let Some(win) = main_window(app) else {
        return;
    };
    let visible = win.is_visible().unwrap_or(false);
    let minimized = win.is_minimized().unwrap_or(false);
    if visible && !minimized {
        hide(app);
    } else {
        show(app);
    }
}

/// A global shortcut should hide only when the window is already in front.
pub fn toggle_from_hotkey(app: &AppHandle) {
    let Some(win) = main_window(app) else {
        return;
    };
    let visible = win.is_visible().unwrap_or(false);
    let minimized = win.is_minimized().unwrap_or(false);
    let focused = win.is_focused().unwrap_or(false);
    if visible && !minimized && focused {
        hide(app);
    } else {
        show(app);
    }
}

pub fn navigate(app: &AppHandle, url: Url) -> tauri::Result<()> {
    if let Some(win) = main_window(app) {
        win.navigate(url)?;
    }
    Ok(())
}

pub fn set_always_on_top(app: &AppHandle, enabled: bool) {
    if let Some(win) = main_window(app) {
        let _ = win.set_always_on_top(enabled);
    }
}

pub fn toggle_pin(app: &AppHandle) {
    let next = !app.state::<AppState>().snapshot().always_on_top;
    app.state::<AppState>()
        .update(|settings| settings.always_on_top = next);
    set_always_on_top(app, next);
    sync_shell_state(app);
}

pub fn toggle_maximize(app: &AppHandle) {
    let Some(win) = main_window(app) else {
        return;
    };
    if win.is_maximized().unwrap_or(false) {
        let _ = win.unmaximize();
    } else {
        let _ = win.maximize();
    }
    sync_shell_state(app);
}

pub fn minimize(app: &AppHandle) {
    if let Some(win) = main_window(app) {
        let _ = win.minimize();
    }
}

pub fn start_drag(app: &AppHandle) {
    let handle = app.clone();
    // Let the navigation callback return before the native move loop starts.
    std::thread::spawn(move || {
        if let Some(win) = main_window(&handle) {
            let _ = win.start_dragging();
        }
    });
}

pub fn sync_shell_state(app: &AppHandle) {
    let Some(win) = main_window(app) else {
        return;
    };
    let settings = app.state::<AppState>().snapshot();
    let maximized = win.is_maximized().unwrap_or(false);
    let _ = win.eval(injected::update_script(
        settings.always_on_top,
        maximized,
        settings.language,
        current_dark(),
    ));
}

fn sync_maximized_state(app: &AppHandle) {
    let Some(win) = main_window(app) else {
        return;
    };
    let maximized = win.is_maximized().unwrap_or(false);
    if LAST_MAXIMIZED.swap(maximized, Ordering::SeqCst) != maximized {
        sync_shell_state(app);
    }
}
