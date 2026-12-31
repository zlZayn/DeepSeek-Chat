use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tauri::webview::{NewWindowResponse, PageLoadEvent, WebviewBuilder};
use tauri::{
    AppHandle, LogicalPosition, LogicalSize, Manager, WebviewUrl, Window, WindowBuilder,
    WindowEvent,
};
use url::Url;

use crate::constants::{
    action, APP_NAME, DEFAULT_HEIGHT, DEFAULT_WIDTH, DOWNLOADS_PAGE, DOWNLOADS_WEBVIEW,
    MAIN_WINDOW, MIN_HEIGHT, MIN_WIDTH, SITE_WEBVIEW, TITLEBAR_PAGE, TITLEBAR_WEBVIEW,
    TOP_BAR_HEIGHT, ZOOM_SIGNAL_PREFIX,
};
use crate::settings::{default_url, validate_url, AppState, WindowGeometry};
use crate::{geometry, injected, navigation, settings_window, tray};

static LAST_MAXIMIZED: AtomicBool = AtomicBool::new(false);
static LAST_MINIMIZED: AtomicBool = AtomicBool::new(false);
static CURRENT_DARK: AtomicBool = AtomicBool::new(false);
static DARK_REPORTED: AtomicBool = AtomicBool::new(false);
static THEME_TOKENS: Mutex<Option<ThemeTokens>> = Mutex::new(None);
static ZOOM_LEVEL: Mutex<f64> = Mutex::new(1.0);
static SITE_BUSY: AtomicBool = AtomicBool::new(false);
static RECLAIM_EXIT_GUARD: AtomicBool = AtomicBool::new(false);
static LAST_GEOMETRY: Mutex<Option<WindowGeometry>> = Mutex::new(None);
const FOCUS_DELAY_MS: u64 = 120;
const ZOOM_MIN: f64 = 0.5;
const ZOOM_MAX: f64 = 3.0;
const ZOOM_STEP: f64 = 0.1;
const IDLE_EVICT_AFTER: Duration = Duration::from_secs(60 * 60);
const IDLE_RETRY: Duration = Duration::from_secs(60);
const MAIN_DESTROY_WAIT_MS: u64 = 3000;

// Main-window lifecycle: `creating` serializes asynchronous creation, `destroying`
// marks an idle reclaim whose old window may still be leaving the manager,
// `focus_on_show` accumulates a show request that arrived mid-creation, and
// `hidden_since` drives idle reclaim while the window is hidden or minimized.
struct MainState {
    creating: bool,
    destroying: bool,
    focus_on_show: bool,
    hidden_since: Option<Instant>,
}

static MAIN_STATE: Mutex<MainState> = Mutex::new(MainState {
    creating: false,
    destroying: false,
    focus_on_show: false,
    hidden_since: None,
});
static MAIN_STATE_CVAR: Condvar = Condvar::new();

fn main_state() -> std::sync::MutexGuard<'static, MainState> {
    MAIN_STATE.lock().unwrap_or_else(|err| err.into_inner())
}

fn notify_main_state() {
    MAIN_STATE_CVAR.notify_all();
}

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
        *guard = Some(tokens.clone());
    }
    sync_shell_state(app);
    crate::downloads::sync_overlay_theme(app, dark);
    if changed {
        settings_window::sync_theme(app);
    }
}

pub fn main_window(app: &AppHandle) -> Option<Window> {
    app.get_window(MAIN_WINDOW)
}

pub fn create_main_window(app: &AppHandle) -> tauri::Result<Window> {
    let win = build_main_window(app)?;
    let _ = win.show();
    let _ = win.set_focus();
    focus_composer(app);
    Ok(win)
}

fn build_main_window(app: &AppHandle) -> tauri::Result<Window> {
    crate::downloads::reset_state();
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

    let download_dir = crate::downloads::download_folder_label(app);
    let download_aria = crate::i18n::download_folder_aria(settings.language, &download_dir);
    let chrome_app = app.clone();
    win.add_child(
        WebviewBuilder::new(TITLEBAR_WEBVIEW, WebviewUrl::App(TITLEBAR_PAGE.into()))
            .initialization_script(injected::titlebar_boot(
                settings.always_on_top,
                false,
                settings.language,
                reported_dark(),
                &theme_tokens(),
                &download_dir,
                &download_aria,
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
            .disable_drag_drop_handler()
            .on_navigation(move |url| navigation::handle(&nav_app, url))
            .on_new_window(|url, _| {
                navigation::open_in_system_browser(&url);
                NewWindowResponse::Deny
            })
            .on_download(move |_, event| crate::downloads::handle_event(&download_app, event))
            .on_document_title_changed(|webview, title| {
                let Some(name) = zoom_signal_action(&title) else {
                    return;
                };
                let app = webview.app_handle();
                match name {
                    action::ZOOM_IN => zoom_in(app),
                    action::ZOOM_OUT => zoom_out(app),
                    action::ZOOM_RESET => zoom_reset(app),
                    _ => {}
                }
            })
            .on_page_load(|webview, payload| {
                if matches!(payload.event(), PageLoadEvent::Started) {
                    SITE_BUSY.store(false, Ordering::SeqCst);
                    return;
                }
                if matches!(payload.event(), PageLoadEvent::Finished) {
                    let app = webview.app_handle();
                    sync_shell_state(app);
                    apply_zoom(app);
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

    let overlay = win.add_child(
        WebviewBuilder::new(DOWNLOADS_WEBVIEW, WebviewUrl::App(DOWNLOADS_PAGE.into()))
            .transparent(true)
            .focused(false)
            .initialization_script(injected::downloads_boot(
                reported_dark(),
                (height - bar).max(0.0),
                settings.language,
            ))
            .on_navigation(navigation::handle_downloads),
        LogicalPosition::new(width, bar),
        LogicalSize::new(412.0, 1.0),
    )?;
    let _ = overlay.hide();

    let event_app = app.clone();
    win.on_window_event(move |event| match event {
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            hide(&event_app);
        }
        WindowEvent::Focused(true) => mark_active(),
        WindowEvent::Destroyed => mark_destroyed(),
        WindowEvent::Resized(_) => {
            layout(&event_app);
            cache_window_geometry(&event_app);
            sync_maximized_state(&event_app);
            sync_minimized_state(&event_app);
        }
        WindowEvent::Moved(_) => cache_window_geometry(&event_app),
        WindowEvent::ScaleFactorChanged {
            scale_factor,
            new_inner_size,
            ..
        } => layout_at(
            &event_app,
            *scale_factor,
            new_inner_size.width,
            new_inner_size.height,
        ),
        _ => {}
    });

    let _ = win.set_always_on_top(settings.always_on_top);
    settings
        .window
        .map_or_else(
            || geometry::initial(app),
            |saved| geometry::clamp(app, saved),
        )
        .apply(&win);
    layout(app);
    LAST_MAXIMIZED.store(false, Ordering::SeqCst);
    LAST_MINIMIZED.store(false, Ordering::SeqCst);
    SITE_BUSY.store(false, Ordering::SeqCst);
    let _ = capture_geometry(&win);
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
    crate::downloads::layout_overlay(app);
}

pub fn reveal(win: &Window) {
    let _ = win.unminimize();
    let _ = win.show();
    let _ = win.set_focus();
}

pub fn show(app: &AppHandle) {
    request_show(app, true);
}

/// Bring the main window forward for the settings popover without touching
/// the composer focus (the popover takes focus right after).
pub fn ensure_visible(app: &AppHandle) {
    request_show(app, false);
}

fn request_show(app: &AppHandle, focus: bool) {
    let mut st = main_state();
    if st.creating || st.destroying {
        queue_show_locked(app, &mut st, focus);
        return;
    }
    let win = app.get_window(MAIN_WINDOW);
    if st.hidden_since.take().is_some() {
        notify_main_state();
    }
    if let Some(win) = win {
        drop(st);
        geometry::clamp_visible(app, &win);
        reveal(&win);
        if focus {
            settings_window::hide(app);
            focus_composer(app);
        }
        tray::refresh(app);
    } else {
        queue_show_locked(app, &mut st, focus);
    }
}

fn queue_show_locked(app: &AppHandle, st: &mut MainState, focus: bool) {
    st.focus_on_show |= focus;
    st.hidden_since = None;
    if !st.creating {
        start_creation_locked(app, st);
    }
    notify_main_state();
}

fn start_creation_locked(app: &AppHandle, st: &mut MainState) {
    if st.creating {
        return;
    }
    st.creating = true;
    let handle = app.clone();
    std::thread::spawn(move || creation_worker(handle));
}

/// Wait until a fresh main window is visible; call only from a background thread.
pub fn wait_until_visible(app: &AppHandle, timeout_ms: u64) -> bool {
    let deadline = Instant::now() + Duration::from_millis(timeout_ms);
    loop {
        let waiting = {
            let st = main_state();
            st.creating || st.destroying
        };
        if !waiting {
            if let Some(win) = app.get_window(MAIN_WINDOW) {
                if win.is_visible().unwrap_or(false) && !win.is_minimized().unwrap_or(false) {
                    return true;
                }
            }
        }
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

pub fn set_site_busy(busy: bool) {
    SITE_BUSY.store(busy, Ordering::SeqCst);
    notify_main_state();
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
    if settings_window::dialog_active() {
        return;
    }
    let Some(win) = main_window(app) else {
        return;
    };
    save_geometry(app);
    if let Err(err) = win.hide() {
        crate::diag::error(format!("failed to hide main window: {err}"));
    } else {
        mark_hidden();
    }
    settings_window::hide(app);
    tray::refresh(app);
}

pub fn save_geometry(app: &AppHandle) {
    let saved = main_window(app)
        .and_then(|win| capture_geometry(&win))
        .or_else(cached_geometry);
    if let Some(saved) = saved {
        if let Err(err) = app
            .state::<AppState>()
            .update(|settings| settings.window = Some(saved))
        {
            crate::diag::error(format!("failed to persist window geometry: {err}"));
        }
    }
}

fn capture_geometry(win: &Window) -> Option<WindowGeometry> {
    let captured = geometry::capture(win)?;
    if let Ok(mut cached) = LAST_GEOMETRY.lock() {
        *cached = Some(captured);
    }
    Some(captured)
}

fn cache_window_geometry(app: &AppHandle) {
    if let Some(win) = main_window(app) {
        let _ = capture_geometry(&win);
    }
}

fn cached_geometry() -> Option<WindowGeometry> {
    LAST_GEOMETRY.lock().ok().and_then(|cached| *cached)
}

/// The tray icon steals focus when clicked, so rely on visibility only.
pub fn toggle_from_tray(app: &AppHandle) {
    let Some(win) = main_window(app) else {
        show(app);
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

/// A global shortcut hides the app when the main window is in front or the
/// settings popover is open; otherwise it brings the main window forward.
pub fn toggle_from_hotkey(app: &AppHandle) {
    let Some(win) = main_window(app) else {
        show(app);
        return;
    };
    let visible = win.is_visible().unwrap_or(false);
    let minimized = win.is_minimized().unwrap_or(false);
    let focused = win.is_focused().unwrap_or(false);
    if hotkey_hides(visible, minimized, focused, settings_window::is_open()) {
        hide(app);
    } else {
        show(app);
    }
}

fn hotkey_hides(visible: bool, minimized: bool, focused: bool, settings_open: bool) -> bool {
    visible && !minimized && (focused || settings_open)
}

fn mark_hidden() {
    let mut st = main_state();
    if st.destroying || st.hidden_since.is_some() {
        return;
    }
    st.hidden_since = Some(Instant::now());
    notify_main_state();
}

fn mark_active() {
    let mut st = main_state();
    if st.hidden_since.take().is_some() {
        notify_main_state();
    }
}

fn mark_destroyed() {
    let mut st = main_state();
    st.destroying = false;
    if st.hidden_since.take().is_some() {
        notify_main_state();
    }
}

fn creation_worker(app: AppHandle) {
    let deadline = Instant::now() + Duration::from_millis(MAIN_DESTROY_WAIT_MS);
    loop {
        if app.get_window(MAIN_WINDOW).is_none() {
            break;
        }
        if Instant::now() >= deadline {
            crate::diag::error("main window was not destroyed in time; reopen skipped");
            let mut st = main_state();
            st.creating = false;
            st.focus_on_show = false;
            notify_main_state();
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    {
        let mut st = main_state();
        st.destroying = false;
    }
    match create_window_on_platform_thread(&app) {
        Ok(win) => {
            let focus = {
                let mut st = main_state();
                st.creating = false;
                let focus = st.focus_on_show;
                st.focus_on_show = false;
                st.hidden_since = None;
                notify_main_state();
                focus
            };
            geometry::clamp_visible(&app, &win);
            reveal(&win);
            sync_shell_state(&app);
            if focus {
                settings_window::hide(&app);
                focus_composer(&app);
            }
            tray::refresh(&app);
        }
        Err(err) => {
            crate::diag::error(format!("failed to create main window: {err}"));
            let has_partial = main_window(&app).is_some();
            {
                let mut st = main_state();
                st.creating = false;
                st.destroying = has_partial;
                st.focus_on_show = false;
                st.hidden_since = None;
                notify_main_state();
            }
            if has_partial {
                destroy_partial_main(&app);
            }
            tray::refresh(&app);
        }
    }
}

fn destroy_partial_main(app: &AppHandle) {
    let Some(win) = main_window(app) else {
        let mut st = main_state();
        st.destroying = false;
        notify_main_state();
        return;
    };
    RECLAIM_EXIT_GUARD.store(true, Ordering::SeqCst);
    if let Err(err) = win.destroy() {
        crate::diag::error(format!("failed to destroy incomplete main window: {err}"));
        RECLAIM_EXIT_GUARD.store(false, Ordering::SeqCst);
        let mut st = main_state();
        st.destroying = false;
        notify_main_state();
    }
}

// Build the main window on the thread the platform requires: Windows builds it
// directly on the calling creation worker; other platforms marshal creation
// to the main thread and wait for the result.
#[cfg(target_os = "windows")]
fn create_window_on_platform_thread(app: &AppHandle) -> Result<Window, String> {
    build_main_window(app).map_err(|err| err.to_string())
}

#[cfg(not(target_os = "windows"))]
fn create_window_on_platform_thread(app: &AppHandle) -> Result<Window, String> {
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    let handle = app.clone();
    app.run_on_main_thread(move || {
        let _ = tx.send(build_main_window(&handle));
    })
    .map_err(|err| err.to_string())?;
    rx.recv()
        .map_err(|_| "main window creation cancelled".to_string())?
        .map_err(|err| err.to_string())
}

pub fn start_idle_watch(app: &AppHandle) {
    let handle = app.clone();
    std::thread::spawn(move || idle_watcher(handle));
}

fn idle_watcher(app: AppHandle) {
    loop {
        let since = {
            let mut st = main_state();
            loop {
                let Some(since) = st.hidden_since else {
                    let (guard, _) = MAIN_STATE_CVAR
                        .wait_timeout(st, IDLE_RETRY)
                        .unwrap_or_else(|err| err.into_inner());
                    st = guard;
                    if st.hidden_since.is_none() && !st.creating && !st.destroying {
                        drop(st);
                        poll_minimized(&app);
                        st = main_state();
                    }
                    continue;
                };
                let deadline = since + IDLE_EVICT_AFTER;
                let now = Instant::now();
                if st.creating || st.destroying {
                    let (guard, _) = MAIN_STATE_CVAR
                        .wait_timeout(st, IDLE_RETRY)
                        .unwrap_or_else(|err| err.into_inner());
                    st = guard;
                    continue;
                }
                if reclaim_due(since, now) {
                    break since;
                }
                let (guard, _) = MAIN_STATE_CVAR
                    .wait_timeout(st, deadline - now)
                    .unwrap_or_else(|err| err.into_inner());
                st = guard;
            }
        };
        if !can_reclaim(&app) {
            let guard = main_state();
            let _ = MAIN_STATE_CVAR.wait_timeout(guard, IDLE_RETRY);
            continue;
        }
        let mut st = main_state();
        let due = st.hidden_since == Some(since)
            && !st.creating
            && !st.destroying
            && reclaim_due(since, Instant::now());
        if !due {
            continue;
        }
        st.destroying = true;
        st.hidden_since = None;
        notify_main_state();
        drop(st);
        reclaim_main(&app);
    }
}

fn can_reclaim(app: &AppHandle) -> bool {
    let Some(win) = main_window(app) else {
        return false;
    };
    let inactive = !win.is_visible().unwrap_or(false) || win.is_minimized().unwrap_or(false);
    inactive
        && eviction_safe(
            settings_window::dialog_active(),
            crate::hotkey::is_recording(),
            crate::downloads::has_active(),
            SITE_BUSY.load(Ordering::SeqCst),
        )
}

fn poll_minimized(app: &AppHandle) {
    let Some(win) = main_window(app) else {
        return;
    };
    if win.is_minimized().unwrap_or(false) {
        settings_window::hide(app);
        if win.is_minimized().unwrap_or(false) {
            mark_hidden();
        }
    }
}

fn eviction_safe(
    dialog_active: bool,
    recording: bool,
    downloads_active: bool,
    site_busy: bool,
) -> bool {
    !(dialog_active || recording || downloads_active || site_busy)
}

fn reclaim_due(since: Instant, now: Instant) -> bool {
    now.saturating_duration_since(since) >= IDLE_EVICT_AFTER
}

fn reclaim_main(app: &AppHandle) {
    save_geometry(app);
    let Some(win) = main_window(app) else {
        let mut st = main_state();
        st.destroying = false;
        notify_main_state();
        return;
    };
    RECLAIM_EXIT_GUARD.store(true, Ordering::SeqCst);
    if let Err(err) = win.destroy() {
        crate::diag::error(format!("failed to destroy idle main window: {err}"));
        RECLAIM_EXIT_GUARD.store(false, Ordering::SeqCst);
        let mut st = main_state();
        st.destroying = false;
        st.hidden_since = Some(Instant::now());
        notify_main_state();
    }
}

/// Destroying the last window for idle reclaim emits an exit request without
/// an exit code; keep the tray and shortcut alive for exactly that request.
pub fn keep_alive_on_reclaim(code: Option<i32>) -> bool {
    if code.is_some() {
        RECLAIM_EXIT_GUARD.store(false, Ordering::SeqCst);
        return false;
    }
    let reclaiming = RECLAIM_EXIT_GUARD.swap(false, Ordering::SeqCst);
    keeps_alive_on_exit_request(code, reclaiming)
}

fn keeps_alive_on_exit_request(code: Option<i32>, reclaiming: bool) -> bool {
    code.is_none() && reclaiming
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
    if let Err(err) = app
        .state::<AppState>()
        .update(|settings| settings.always_on_top = next)
    {
        crate::diag::error(format!("failed to toggle always-on-top: {err}"));
        return;
    }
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
    if settings_window::dialog_active() {
        return;
    }
    if let Some(win) = main_window(app) {
        save_geometry(app);
        if let Err(err) = win.minimize() {
            crate::diag::error(format!("failed to minimize main window: {err}"));
        } else {
            mark_hidden();
        }
    }
    settings_window::hide(app);
    tray::refresh(app);
    #[cfg(target_os = "macos")]
    {
        // macOS may not emit a resize event when miniaturizing.
        let handle = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(200));
            tray::refresh(&handle);
        });
    }
}

pub fn start_drag(app: &AppHandle) {
    #[cfg(target_os = "macos")]
    {
        // macOS titlebar drag uses window_drag::start_window_drag.
        let _ = app;
    }
    #[cfg(not(target_os = "macos"))]
    {
        let handle = app.clone();
        // Let the navigation callback return before the native move loop starts.
        std::thread::spawn(move || {
            if let Some(win) = main_window(&handle) {
                let _ = win.start_dragging();
            }
        });
    }
}

pub fn zoom_in(app: &AppHandle) {
    step_zoom(app, ZOOM_STEP);
}

pub fn zoom_out(app: &AppHandle) {
    step_zoom(app, -ZOOM_STEP);
}

pub fn zoom_reset(app: &AppHandle) {
    set_zoom(app, 1.0);
}

fn step_zoom(app: &AppHandle, delta: f64) {
    let current = ZOOM_LEVEL.lock().map(|zoom| *zoom).unwrap_or(1.0);
    set_zoom(app, current + delta);
}

fn set_zoom(app: &AppHandle, level: f64) {
    let level = ((level.clamp(ZOOM_MIN, ZOOM_MAX)) * 100.0).round() / 100.0;
    if let Ok(mut zoom) = ZOOM_LEVEL.lock() {
        *zoom = level;
    }
    apply_zoom(app);
}

fn zoom_signal_action(title: &str) -> Option<&str> {
    let rest = title.strip_prefix(ZOOM_SIGNAL_PREFIX)?;
    let (action, _seq) = rest.split_once(':')?;
    Some(action)
}

fn apply_zoom(app: &AppHandle) {
    let level = ZOOM_LEVEL.lock().map(|zoom| *zoom).unwrap_or(1.0);
    if let Some(site) = app.get_webview(SITE_WEBVIEW) {
        let _ = site.set_zoom(level);
    }
}

pub fn sync_shell_state(app: &AppHandle) {
    let (Some(win), Some(titlebar)) = (main_window(app), app.get_webview(TITLEBAR_WEBVIEW)) else {
        return;
    };
    let settings = app.state::<AppState>().snapshot();
    let maximized = win.is_maximized().unwrap_or(false);
    let download_dir = crate::downloads::download_folder_label(app);
    let download_aria = crate::i18n::download_folder_aria(settings.language, &download_dir);
    let _ = titlebar.eval(injected::update_script(
        settings.always_on_top,
        maximized,
        settings.language,
        reported_dark(),
        &theme_tokens(),
        &download_dir,
        &download_aria,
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
            mark_hidden();
        } else {
            mark_active();
        }
        tray::refresh(app);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hotkey_hides_frontmost_or_settings_open_window() {
        assert!(hotkey_hides(true, false, true, false));
        assert!(hotkey_hides(true, false, false, true));
        assert!(!hotkey_hides(true, false, false, false));
        assert!(!hotkey_hides(false, false, true, false));
        assert!(!hotkey_hides(true, true, true, true));
    }

    #[test]
    fn reclaims_after_idle_timeout() {
        let now = Instant::now();
        assert!(!reclaim_due(
            now,
            now + IDLE_EVICT_AFTER - Duration::from_secs(1)
        ));
        assert!(reclaim_due(now, now + IDLE_EVICT_AFTER));
        assert!(reclaim_due(
            now,
            now + IDLE_EVICT_AFTER + Duration::from_secs(1)
        ));
    }

    #[test]
    fn skips_reclaim_while_work_is_active() {
        assert!(eviction_safe(false, false, false, false));
        assert!(!eviction_safe(true, false, false, false));
        assert!(!eviction_safe(false, true, false, false));
        assert!(!eviction_safe(false, false, true, false));
        assert!(!eviction_safe(false, false, false, true));
    }

    #[test]
    fn only_reclaim_exit_request_is_kept_alive() {
        assert!(keeps_alive_on_exit_request(None, true));
        assert!(!keeps_alive_on_exit_request(None, false));
        assert!(!keeps_alive_on_exit_request(Some(0), true));
    }

    #[test]
    fn parses_zoom_signal_title() {
        assert_eq!(
            zoom_signal_action("__dsc_zoom__:zoom-in:3"),
            Some(action::ZOOM_IN)
        );
        assert_eq!(
            zoom_signal_action("__dsc_zoom__:zoom-reset:1"),
            Some(action::ZOOM_RESET)
        );
        assert_eq!(zoom_signal_action("__dsc_zoom__:zoom-in"), None);
        assert_eq!(zoom_signal_action("DeepSeek - Into the Unknown"), None);
    }
}
