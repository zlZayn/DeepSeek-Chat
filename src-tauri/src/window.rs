use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::webview::{DownloadEvent, NewWindowResponse, PageLoadEvent, WebviewBuilder};
use tauri::{
    AppHandle, LogicalPosition, LogicalSize, Manager, WebviewUrl, Window, WindowBuilder,
    WindowEvent,
};
use url::Url;

use crate::constants::{
    APP_NAME, DEFAULT_HEIGHT, DEFAULT_WIDTH, MAIN_WINDOW, MIN_HEIGHT, MIN_WIDTH, SITE_WEBVIEW,
    TITLEBAR_PAGE, TITLEBAR_WEBVIEW, TOP_BAR_HEIGHT,
};
use crate::settings::{default_url, validate_url, AppState};
use crate::{geometry, injected, navigation, settings_window, tray};

static LAST_MAXIMIZED: AtomicBool = AtomicBool::new(false);
static LAST_MINIMIZED: AtomicBool = AtomicBool::new(false);
static CURRENT_DARK: AtomicBool = AtomicBool::new(false);
static DARK_REPORTED: AtomicBool = AtomicBool::new(false);
static THEME_TOKENS: Mutex<Option<ThemeTokens>> = Mutex::new(None);
const FOCUS_DELAY_MS: u64 = 120;

/// Site palette forwarded to the title bar. Missing keys keep CSS fallbacks.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct ThemeTokens {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bg: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fg: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub border: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hover: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accent: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brand: Option<String>,
}

pub fn current_dark() -> bool {
    CURRENT_DARK.load(Ordering::SeqCst)
}

/// `None` until the site reports; the shell follows the system preference until then.
pub fn reported_dark() -> Option<bool> {
    DARK_REPORTED.load(Ordering::SeqCst).then(current_dark)
}

pub fn theme_tokens() -> ThemeTokens {
    THEME_TOKENS
        .lock()
        .ok()
        .and_then(|tokens| tokens.clone())
        .unwrap_or_default()
}

/// The target site is the single source of truth for light/dark appearance.
pub fn apply_theme(app: &AppHandle, dark: bool, tokens: ThemeTokens) {
    DARK_REPORTED.store(true, Ordering::SeqCst);
    let changed = CURRENT_DARK.swap(dark, Ordering::SeqCst) != dark;
    if let Ok(mut guard) = THEME_TOKENS.lock() {
        *guard = Some(tokens);
    }
    sync_shell_state(app);
    if changed {
        settings_window::sync_theme(app);
    }
}

pub fn main_window(app: &AppHandle) -> Option<Window> {
    app.get_window(MAIN_WINDOW)
}

pub fn create_main_window(app: &AppHandle, show: bool) -> tauri::Result<Window> {
    let settings = app.state::<AppState>().snapshot();
    let url = validate_url(&settings.url).unwrap_or_else(|_| default_url());

    let win = WindowBuilder::new(app, MAIN_WINDOW)
        .title(APP_NAME)
        .inner_size(DEFAULT_WIDTH, DEFAULT_HEIGHT)
        .min_inner_size(MIN_WIDTH as f64, MIN_HEIGHT as f64)
        .resizable(true)
        .decorations(false)
        .shadow(true)
        .visible(false)
        .build()?;

    let scale = win.scale_factor()?;
    let size = win.inner_size()?;
    let width = size.width as f64 / scale;
    let height = size.height as f64 / scale;
    let bar = TOP_BAR_HEIGHT as f64;

    let chrome_app = app.clone();
    win.add_child(
        WebviewBuilder::new(TITLEBAR_WEBVIEW, WebviewUrl::App(TITLEBAR_PAGE.into()))
            .initialization_script(injected::titlebar_boot(
                settings.always_on_top,
                false,
                settings.language,
                reported_dark(),
                &theme_tokens(),
            ))
            .on_navigation(move |url| navigation::handle_chrome(&chrome_app, url)),
        LogicalPosition::new(0.0, 0.0),
        LogicalSize::new(width, bar),
    )?;

    let nav_app = app.clone();
    let download_app = app.clone();
    win.add_child(
        WebviewBuilder::new(SITE_WEBVIEW, WebviewUrl::External(url))
            .initialization_script(injected::site_script())
            .zoom_hotkeys_enabled(true)
            .disable_drag_drop_handler()
            .on_navigation(move |url| navigation::handle(&nav_app, url))
            .on_new_window(|url, _| {
                navigation::open_in_system_browser(&url);
                NewWindowResponse::Deny
            })
            .on_download(move |_, event| match event {
                DownloadEvent::Requested { destination, .. } => {
                    if let Some(dir) = crate::downloads::configured_dir(&download_app) {
                        if let Some(name) = destination.file_name().map(|name| name.to_os_string())
                        {
                            *destination = crate::downloads::unique_path(&dir, &name);
                        }
                    }
                    true
                }
                DownloadEvent::Finished { url, path, success } => {
                    let language = download_app.state::<AppState>().snapshot().language;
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
                                crate::i18n::download_done(language, &name, &folder)
                            }
                            None => crate::i18n::download_done(language, "", ""),
                        }
                    } else {
                        let name = url.as_str().rsplit('/').next().unwrap_or("");
                        crate::i18n::download_failed(language, name)
                    };
                    if let Some(webview) = download_app.get_webview(SITE_WEBVIEW) {
                        let script = format!(
                            "window.__dscDownloadNotice && window.__dscDownloadNotice({});",
                            serde_json::json!(notice)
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
            })
            .on_page_load(|webview, payload| {
                if matches!(payload.event(), PageLoadEvent::Finished) {
                    let app = webview.app_handle();
                    sync_shell_state(app);
                    let focused = main_window(app)
                        .map(|win| win.is_focused().unwrap_or(false))
                        .unwrap_or(false);
                    if focused {
                        focus_composer(app);
                    }
                }
            }),
        LogicalPosition::new(0.0, bar),
        LogicalSize::new(width, (height - bar).max(0.0)),
    )?;

    let event_app = app.clone();
    win.on_window_event(move |event| match event {
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            hide(&event_app);
        }
        WindowEvent::Resized(_) => {
            layout(&event_app);
            sync_maximized_state(&event_app);
            sync_minimized_state(&event_app);
        }
        WindowEvent::ScaleFactorChanged {
            scale_factor,
            new_inner_size,
            ..
        } => layout_at(&event_app, *scale_factor, new_inner_size.width, new_inner_size.height),
        _ => {}
    });

    let _ = win.set_always_on_top(settings.always_on_top);
    settings
        .window
        .map_or_else(|| geometry::initial(app), |saved| geometry::clamp(app, saved))
        .apply(&win);
    layout(app);

    if show {
        let _ = win.show();
        let _ = win.set_focus();
        focus_composer(app);
    }
    Ok(win)
}

/// Lay out the title bar and site webviews for the current window size.
fn layout(app: &AppHandle) {
    let Some(win) = main_window(app) else {
        return;
    };
    let (Ok(scale), Ok(size)) = (win.scale_factor(), win.inner_size()) else {
        return;
    };
    layout_at(app, scale, size.width, size.height);
}

fn layout_at(app: &AppHandle, scale: f64, width_px: u32, height_px: u32) {
    if scale <= 0.0 {
        return;
    }
    let width = width_px as f64 / scale;
    let height = height_px as f64 / scale;
    let bar = TOP_BAR_HEIGHT as f64;

    if let Some(titlebar) = app.get_webview(TITLEBAR_WEBVIEW) {
        let _ = titlebar.set_position(LogicalPosition::new(0.0, 0.0));
        let _ = titlebar.set_size(LogicalSize::new(width, bar));
    }
    if let Some(site) = app.get_webview(SITE_WEBVIEW) {
        let _ = site.set_position(LogicalPosition::new(0.0, bar));
        let _ = site.set_size(LogicalSize::new(width, (height - bar).max(0.0)));
    }
}

pub fn reveal(win: &Window) {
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
    focus_composer(app);
    tray::refresh(app);
}

/// Bring the main window forward for the settings popover without touching
/// the composer focus (the popover takes focus right after).
pub fn ensure_visible(app: &AppHandle) {
    let Some(win) = main_window(app) else {
        return;
    };
    geometry::clamp_visible(app, &win);
    reveal(&win);
    tray::refresh(app);
}

/// Give the site webview focus and land the caret in the chat composer.
fn focus_composer(app: &AppHandle) {
    let Some(site) = app.get_webview(SITE_WEBVIEW) else {
        return;
    };
    let handle = app.clone();
    let script = injected::focus_composer_script();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(FOCUS_DELAY_MS));
        let focused = main_window(&handle)
            .map(|win| win.is_focused().unwrap_or(false))
            .unwrap_or(false);
        if !focused || settings_window::is_open() {
            return;
        }
        let _ = site.set_focus();
        let _ = site.eval(script);
    });
}

pub fn hide(app: &AppHandle) {
    let Some(win) = main_window(app) else {
        return;
    };
    save_geometry(app);
    let _ = win.hide();
    settings_window::hide(app);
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
    if let Some(site) = app.get_webview(SITE_WEBVIEW) {
        site.navigate(url)?;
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
    tray::refresh(app);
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
    settings_window::hide(app);
    tray::refresh(app);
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
    let (Some(win), Some(titlebar)) = (main_window(app), app.get_webview(TITLEBAR_WEBVIEW)) else {
        return;
    };
    let settings = app.state::<AppState>().snapshot();
    let maximized = win.is_maximized().unwrap_or(false);
    let _ = titlebar.eval(injected::update_script(
        settings.always_on_top,
        maximized,
        settings.language,
        reported_dark(),
        &theme_tokens(),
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

fn sync_minimized_state(app: &AppHandle) {
    let Some(win) = main_window(app) else {
        return;
    };
    let minimized = win.is_minimized().unwrap_or(false);
    if LAST_MINIMIZED.swap(minimized, Ordering::SeqCst) != minimized {
        if minimized {
            settings_window::hide(app);
        }
        tray::refresh(app);
    }
}
