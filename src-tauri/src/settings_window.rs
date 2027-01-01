use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::window::Color;
use tauri::{
    AppHandle, LogicalPosition, LogicalSize, Manager, PhysicalPosition, PhysicalSize,
    WebviewBuilder, WebviewUrl, Window, WindowBuilder, WindowEvent,
};

use crate::constants::{
    APP_NAME, SETTINGS_HEIGHT, SETTINGS_PAGE, SETTINGS_WIDTH, SETTINGS_WINDOW, TOP_BAR_HEIGHT,
};
use crate::injected;
use crate::window;

// Popover lifecycle: WANTED is the visible intent, OPEN_GATE serializes the
// creation handshake and remembers a retry requested while creation is running,
// PRESENTED marks the popover as shown (is_open), and REVEAL_GENERATION
// cancels pending blur timers and reveal fallbacks. Menu, tray and gear entry
// points toggle the popover: an open popover closes. Closing destroys the
// window and its webview so nothing stays resident; the next open builds a
// fresh one. DIALOG_ACTIVE/PENDING_HIDE defer hiding while a native dialog is
// open; BLUR_HIDDEN briefly suppresses a gear click that raced with blur-hide;
// CONTENT_HEIGHT is the last CSS height reported by the page.
#[derive(Debug, Default, PartialEq, Eq)]
struct OpenGate {
    opening: bool,
    retry: bool,
}

impl OpenGate {
    fn arrive(&mut self) -> bool {
        if self.opening {
            self.retry = true;
            false
        } else {
            self.opening = true;
            true
        }
    }

    fn complete(&mut self, allow_retry: bool) -> bool {
        self.opening = false;
        if std::mem::take(&mut self.retry) && allow_retry {
            self.opening = true;
            true
        } else {
            false
        }
    }
}

static OPEN_GATE: Mutex<OpenGate> = Mutex::new(OpenGate {
    opening: false,
    retry: false,
});
static PRESENTED: AtomicBool = AtomicBool::new(false);
static WANTED: AtomicBool = AtomicBool::new(false);
static REVEAL_GENERATION: AtomicU64 = AtomicU64::new(0);
static REFIT_GUARD: AtomicBool = AtomicBool::new(false);
static BLUR_HIDDEN: Mutex<Option<Instant>> = Mutex::new(None);
static CONTENT_HEIGHT: Mutex<f64> = Mutex::new(0.0);
static DIALOG_ACTIVE: AtomicBool = AtomicBool::new(false);
static PENDING_HIDE: AtomicBool = AtomicBool::new(false);
const REVEAL_FALLBACK_MS: u64 = 1500;
const BLUR_HIDE_DELAY_MS: u64 = 160;
const GEAR_REOPEN_GUARD_MS: u64 = 150;
const REOPEN_WAIT_MS: u64 = 1000;
const POPOVER_MAIN_WAIT_MS: u64 = 5000;
const POPOVER_MARGIN: f64 = 10.0;
const MIN_HEIGHT: f64 = 360.0;
const MAX_HEIGHT: f64 = 1200.0;
const BACKGROUND_LIGHT: Color = Color(255, 255, 255, 255);
const BACKGROUND_DARK: Color = Color(21, 21, 23, 255);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct WorkArea {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PopoverGeometry {
    width: u32,
    height: u32,
    x: i32,
    y: i32,
}

pub fn is_open() -> bool {
    WANTED.load(Ordering::SeqCst) && PRESENTED.load(Ordering::SeqCst)
}

/// Toggle the popover from the tray or the macOS menu.
pub fn toggle(app: &AppHandle) {
    toggle_impl(app, false);
}

/// Toggle from the titlebar gear, ignoring a click that raced with blur-hide.
pub fn toggle_from_gear(app: &AppHandle) {
    toggle_impl(app, true);
}

fn toggle_impl(app: &AppHandle, from_gear: bool) {
    window::ensure_visible(app);

    match open_action(
        app.get_window(SETTINGS_WINDOW).is_some(),
        WANTED.load(Ordering::SeqCst),
        from_gear,
        blurred_recently(),
    ) {
        OpenAction::Ignore => clear_blur_mark(),
        OpenAction::Hide => hide(app),
        OpenAction::Reopen => reopen_after_destroy(app),
        OpenAction::Create => {
            set_intent();
            request_create(app);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OpenAction {
    /// A gear click that raced with blur-hide must not reopen the popover.
    Ignore,
    /// The popover is open; the toggle closes it.
    Hide,
    /// The old window is still being destroyed; build a new one once it is gone.
    Reopen,
    /// No popover window exists; build one.
    Create,
}

fn open_action(window_exists: bool, wanted: bool, from_gear: bool, blurred: bool) -> OpenAction {
    if from_gear && blurred {
        OpenAction::Ignore
    } else if window_exists {
        if wanted {
            OpenAction::Hide
        } else {
            OpenAction::Reopen
        }
    } else {
        OpenAction::Create
    }
}

fn reopen_after_destroy(app: &AppHandle) {
    // The previous popover is still being destroyed asynchronously; record the
    // reopen intent and build a fresh window once the old one is gone.
    set_intent();
    destroy(app);
    let handle = app.clone();
    std::thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_millis(REOPEN_WAIT_MS);
        while handle.get_window(SETTINGS_WINDOW).is_some() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
        if handle.get_window(SETTINGS_WINDOW).is_some() {
            crate::diag::error("settings window was not destroyed in time; reopen skipped");
            dismiss();
            return;
        }
        if main_visible(&handle) {
            request_create(&handle);
        } else {
            dismiss();
        }
    });
}

fn set_intent() {
    WANTED.store(true, Ordering::SeqCst);
    REVEAL_GENERATION.fetch_add(1, Ordering::SeqCst);
}

fn open_gate() -> std::sync::MutexGuard<'static, OpenGate> {
    OPEN_GATE.lock().unwrap_or_else(|err| err.into_inner())
}

fn request_create(app: &AppHandle) {
    if !open_gate().arrive() {
        return;
    }
    if !WANTED.load(Ordering::SeqCst) {
        finish_opening(app);
        return;
    }
    spawn_create_worker(app);
}

fn spawn_create_worker(app: &AppHandle) {
    let handle = app.clone();
    std::thread::spawn(move || {
        if !window::wait_until_visible(&handle, POPOVER_MAIN_WAIT_MS) {
            crate::diag::error("failed to open settings window: main window unavailable");
            finish_opening(&handle);
            return;
        }
        #[cfg(target_os = "windows")]
        {
            // Creating a webview from the main thread inside callbacks can deadlock on Windows.
            create_if_wanted(&handle);
        }
        #[cfg(not(target_os = "windows"))]
        {
            // macOS can only create windows on the main thread.
            let target = handle.clone();
            if let Err(err) = handle.run_on_main_thread(move || create_if_wanted(&target)) {
                crate::diag::error(format!(
                    "failed to schedule settings window creation: {err}"
                ));
                finish_opening(&handle);
            }
        }
    });
}

fn create_if_wanted(handle: &AppHandle) {
    if WANTED.load(Ordering::SeqCst) && handle.get_window(SETTINGS_WINDOW).is_none() {
        match create(handle) {
            Ok(()) => {
                if handle.get_window(SETTINGS_WINDOW).is_none() {
                    // The main window was unavailable, so nothing was built.
                    crate::diag::error("failed to open settings window: main window unavailable");
                } else if WANTED.load(Ordering::SeqCst) {
                    spawn_reveal_fallback(handle.clone(), REVEAL_GENERATION.load(Ordering::SeqCst));
                } else {
                    // Closed while the window was still being built.
                    destroy(handle);
                }
            }
            Err(err) => {
                crate::diag::error(format!("failed to open settings window: {err}"));
                destroy(handle);
            }
        }
    }
    finish_opening(handle);
}

fn finish_opening(app: &AppHandle) {
    let spawn = {
        let mut gate = open_gate();
        let allow_retry =
            WANTED.load(Ordering::SeqCst) && app.get_window(SETTINGS_WINDOW).is_none();
        gate.complete(allow_retry)
    };
    if spawn {
        spawn_create_worker(app);
    }
}

fn create(app: &AppHandle) -> tauri::Result<()> {
    let Some(main) = window::main_window(app) else {
        return Ok(());
    };
    let dark = window::current_dark();
    let background = settings_background(dark);
    PRESENTED.store(false, Ordering::SeqCst);
    if let Ok(mut height) = CONTENT_HEIGHT.lock() {
        *height = 0.0;
    }
    let win = WindowBuilder::new(app, SETTINGS_WINDOW)
        .title(APP_NAME)
        .inner_size(SETTINGS_WIDTH, SETTINGS_HEIGHT)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .decorations(false)
        .shadow(true)
        .skip_taskbar(true)
        .visible(false)
        .background_color(background)
        .parent(&main)?
        .build()?;

    let handle = app.clone();
    win.on_window_event(move |event| match event {
        WindowEvent::Focused(false) => schedule_blur_hide(handle.clone()),
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            hide(&handle);
        }
        WindowEvent::Resized(_) => sync_webview(&handle),
        WindowEvent::ScaleFactorChanged { .. } => refit(&handle),
        _ => {}
    });
    win.add_child(
        WebviewBuilder::new(SETTINGS_WINDOW, WebviewUrl::App(SETTINGS_PAGE.into()))
            .background_color(background)
            .initialization_script(injected::settings_boot(dark)),
        LogicalPosition::new(0.0, 0.0),
        LogicalSize::new(SETTINGS_WIDTH, SETTINGS_HEIGHT),
    )?;
    Ok(())
}

fn settings_background(dark: bool) -> Color {
    if dark {
        BACKGROUND_DARK
    } else {
        BACKGROUND_LIGHT
    }
}

/// Hotkey state is serialized on the main thread, so background hide paths
/// must marshal the recording cleanup there.
fn clear_recording_on_main(app: &AppHandle) {
    let handle = app.clone();
    if let Err(err) = app.run_on_main_thread(move || {
        crate::hotkey::set_recording(&handle, false);
        #[cfg(target_os = "macos")]
        crate::macos_menu::ensure_installed(&handle);
    }) {
        crate::diag::error(format!(
            "failed to schedule shortcut recording cleanup: {err}"
        ));
    }
}

/// Withdraw the popover when the main window hides or minimizes.
pub fn hide(app: &AppHandle) {
    if DIALOG_ACTIVE.load(Ordering::SeqCst) {
        PENDING_HIDE.store(true, Ordering::SeqCst);
        if DIALOG_ACTIVE.load(Ordering::SeqCst) {
            return;
        }
        PENDING_HIDE.store(false, Ordering::SeqCst);
    }
    hide_now(app);
}

fn hide_now(app: &AppHandle) {
    clear_blur_mark();
    close_popover(app);
    #[cfg(target_os = "macos")]
    crate::macos_menu::ensure_installed(app);
}

/// Drops the visible intent, restores a paused shortcut and destroys the
/// popover window together with its webview.
fn close_popover(app: &AppHandle) {
    clear_recording_on_main(app);
    clear_intent();
    destroy(app);
}

fn clear_intent() {
    WANTED.store(false, Ordering::SeqCst);
    REVEAL_GENERATION.fetch_add(1, Ordering::SeqCst);
}

/// Clears the open intent when the popover cannot be shown.
fn dismiss() {
    clear_intent();
}

fn destroy(app: &AppHandle) {
    PRESENTED.store(false, Ordering::SeqCst);
    if let Some(win) = app.get_window(SETTINGS_WINDOW) {
        if let Err(err) = win.destroy() {
            crate::diag::error(format!("failed to destroy settings window: {err}"));
        }
    }
}

/// Keeps the popover visible while a native file dialog owns focus and
/// applies any hide request that arrived in the meantime when the dialog ends.
pub struct DialogGuard {
    app: AppHandle,
}

impl DialogGuard {
    pub fn acquire(app: &AppHandle) -> Option<Self> {
        DIALOG_ACTIVE
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .ok()
            .map(|_| Self { app: app.clone() })
    }
}

pub fn dialog_active() -> bool {
    DIALOG_ACTIVE.load(Ordering::SeqCst)
}

impl Drop for DialogGuard {
    fn drop(&mut self) {
        DIALOG_ACTIVE.store(false, Ordering::SeqCst);
        REVEAL_GENERATION.fetch_add(1, Ordering::SeqCst);
        if PENDING_HIDE.swap(false, Ordering::SeqCst) {
            hide(&self.app);
        }
    }
}

pub fn sync_theme(app: &AppHandle) {
    let dark = window::current_dark();
    let background = settings_background(dark);
    if let Some(win) = app.get_window(SETTINGS_WINDOW) {
        let _ = win.set_background_color(Some(background));
    }
    if let Some(webview) = app.get_webview(SETTINGS_WINDOW) {
        let _ = webview.set_background_color(Some(background));
        let script = format!(
            "if (window.__dscSettingsBoot) window.__dscSettingsBoot.dark = {dark}; \
             window.__dscSetTheme && window.__dscSetTheme({dark});"
        );
        let _ = webview.eval(script);
    }
}

/// Resize and show the popover using the page-reported height in CSS pixels.
pub fn fit(app: &AppHandle, height: f64) -> Result<(), String> {
    let win = app
        .get_window(SETTINGS_WINDOW)
        .ok_or_else(|| "settings window not found".to_string())?;
    let height = if height.is_finite() {
        height.clamp(MIN_HEIGHT, MAX_HEIGHT)
    } else {
        stored_height()
    };
    if let Ok(mut stored) = CONTENT_HEIGHT.lock() {
        *stored = height;
    }
    apply_layout(app, &win, height)?;
    if !win.is_visible().unwrap_or(false) && WANTED.load(Ordering::SeqCst) && main_visible(app) {
        present(app, &win);
    }
    Ok(())
}

fn present(app: &AppHandle, win: &Window) {
    PRESENTED.store(true, Ordering::SeqCst);
    clear_blur_mark();
    window::reveal(win);
    if let Some(webview) = app.get_webview(SETTINGS_WINDOW) {
        let _ = webview.set_focus();
    }
}

fn main_visible(app: &AppHandle) -> bool {
    window::main_window(app)
        .map(|main| main.is_visible().unwrap_or(false) && !main.is_minimized().unwrap_or(false))
        .unwrap_or(false)
}

fn apply_layout(app: &AppHandle, win: &Window, height_css: f64) -> Result<(), String> {
    let Some(main) = window::main_window(app) else {
        return Ok(());
    };
    let (Ok(inner_pos), Ok(inner_size)) = (main.inner_position(), main.inner_size()) else {
        return Ok(());
    };
    let center_x = inner_pos.x as f64 + inner_size.width as f64 / 2.0;
    let center_y = inner_pos.y as f64 + inner_size.height as f64 / 2.0;
    #[cfg(target_os = "macos")]
    let (center_x, center_y) = {
        // tao expects logical points for monitor_from_point on macOS.
        let window_scale = main.scale_factor().unwrap_or(1.0);
        if window_scale > 0.0 {
            (center_x / window_scale, center_y / window_scale)
        } else {
            (center_x, center_y)
        }
    };
    let monitor = main
        .monitor_from_point(center_x, center_y)
        .ok()
        .flatten()
        .or_else(|| main.current_monitor().ok().flatten());
    let Some(monitor) = monitor else {
        return Ok(());
    };
    let scale = monitor.scale_factor();
    if !scale.is_finite() || scale <= 0.0 {
        return Ok(());
    }
    let area = monitor.work_area();
    let work = WorkArea {
        x: area.position.x,
        y: area.position.y,
        width: area.size.width,
        height: area.size.height,
    };

    // Land on the target monitor first so DPI-dependent window offsets match it.
    if (win.scale_factor().unwrap_or(scale) - scale).abs() > 0.001 {
        let rough = PhysicalPosition::new(
            work.x + (work.width / 2) as i32,
            work.y + (work.height / 2) as i32,
        );
        let _ = win.set_position(rough);
    }
    let offset = match (win.outer_size(), win.inner_size()) {
        (Ok(outer), Ok(inner)) => (
            (outer.width as i32 - inner.width as i32).max(0),
            (outer.height as i32 - inner.height as i32).max(0),
        ),
        _ => (0, 0),
    };
    let geometry = compute_popover(
        height_css,
        scale,
        work,
        (
            inner_pos.x,
            inner_pos.y,
            inner_size.width,
            inner_size.height,
        ),
        offset,
    );
    win.set_size(PhysicalSize::new(geometry.width, geometry.height))
        .map_err(|err| err.to_string())?;
    sync_webview_px(app, geometry.width, geometry.height);
    win.set_position(PhysicalPosition::new(geometry.x, geometry.y))
        .map_err(|err| err.to_string())?;
    Ok(())
}

/// Center on the main window's content area (below the title bar) and keep
/// the whole popover inside the monitor work area.
fn compute_popover(
    content_height: f64,
    scale: f64,
    work: WorkArea,
    main_inner: (i32, i32, u32, u32),
    offset: (i32, i32),
) -> PopoverGeometry {
    let margin = (POPOVER_MARGIN * scale).round() as i32;
    let (offset_w, offset_h) = offset;
    let avail_w = (work.width as i32 - 2 * margin - offset_w).max(1);
    let avail_h = (work.height as i32 - 2 * margin - offset_h).max(1);

    let width = ((SETTINGS_WIDTH * scale).round() as i32).clamp(1, avail_w) as u32;
    let height = ((content_height.clamp(MIN_HEIGHT, MAX_HEIGHT) * scale).round() as i32)
        .clamp(1, avail_h) as u32;
    let outer_w = width as i32 + offset_w;
    let outer_h = height as i32 + offset_h;

    let (main_x, main_y, main_w, main_h) = main_inner;
    let bar = (TOP_BAR_HEIGHT as f64 * scale).round() as i32;
    let content_top = main_y + bar.min(main_h as i32);
    let content_h = (main_h as i32 - bar).max(0);
    let mut x = main_x + (main_w as i32 - outer_w) / 2;
    let mut y = content_top + (content_h - outer_h) / 2;

    let min_x = work.x + margin;
    let max_x = (work.x + work.width as i32 - margin - outer_w).max(min_x);
    x = x.clamp(min_x, max_x);
    let min_y = work.y + margin;
    let max_y = (work.y + work.height as i32 - margin - outer_h).max(min_y);
    y = y.clamp(min_y, max_y);
    let floor = content_top.min(max_y);
    if floor > min_y {
        y = y.max(floor);
    }

    PopoverGeometry {
        width,
        height,
        x,
        y,
    }
}

fn sync_webview(app: &AppHandle) {
    let Some(win) = app.get_window(SETTINGS_WINDOW) else {
        return;
    };
    let Ok(size) = win.inner_size() else {
        return;
    };
    if size.width > 0 && size.height > 0 {
        sync_webview_px(app, size.width, size.height);
    }
}

fn sync_webview_px(app: &AppHandle, width: u32, height: u32) {
    if let Some(webview) = app.get_webview(SETTINGS_WINDOW) {
        let _ = webview.set_size(PhysicalSize::new(width, height));
    }
}

fn refit(app: &AppHandle) {
    if REFIT_GUARD.swap(true, Ordering::SeqCst) {
        return;
    }
    if let Some(win) = app.get_window(SETTINGS_WINDOW) {
        let height = stored_height();
        let _ = apply_layout(app, &win, height);
    }
    REFIT_GUARD.store(false, Ordering::SeqCst);
}

fn stored_height() -> f64 {
    CONTENT_HEIGHT
        .lock()
        .ok()
        .map(|height| *height)
        .filter(|height| *height > 0.0)
        .unwrap_or(SETTINGS_HEIGHT)
}

fn schedule_blur_hide(app: AppHandle) {
    let generation = REVEAL_GENERATION.load(Ordering::SeqCst);
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(BLUR_HIDE_DELAY_MS));
        if REVEAL_GENERATION.load(Ordering::SeqCst) != generation {
            return;
        }
        if DIALOG_ACTIVE.load(Ordering::SeqCst) {
            return;
        }
        if let Some(win) = app.get_window(SETTINGS_WINDOW) {
            if win.is_visible().unwrap_or(false) && !win.is_focused().unwrap_or(false) {
                if let Ok(mut at) = BLUR_HIDDEN.lock() {
                    *at = Some(Instant::now());
                }
                close_popover(&app);
            }
        }
    });
}

fn blurred_recently() -> bool {
    BLUR_HIDDEN
        .lock()
        .ok()
        .and_then(|at| *at)
        .is_some_and(|at| at.elapsed() < Duration::from_millis(GEAR_REOPEN_GUARD_MS))
}

fn clear_blur_mark() {
    if let Ok(mut at) = BLUR_HIDDEN.lock() {
        *at = None;
    }
}

fn spawn_reveal_fallback(handle: AppHandle, generation: u64) {
    // Show the popover even if the page fails to report its fitted size.
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(REVEAL_FALLBACK_MS));
        if REVEAL_GENERATION.load(Ordering::SeqCst) != generation {
            return;
        }
        let Some(win) = handle.get_window(SETTINGS_WINDOW) else {
            return;
        };
        if main_visible(&handle)
            && WANTED.load(Ordering::SeqCst)
            && !PRESENTED.load(Ordering::SeqCst)
            && !win.is_visible().unwrap_or(true)
        {
            let height = stored_height();
            let _ = apply_layout(&handle, &win, height);
            present(&handle, &win);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn work(x: i32, y: i32, width: u32, height: u32) -> WorkArea {
        WorkArea {
            x,
            y,
            width,
            height,
        }
    }

    #[test]
    fn centers_on_main_content_area() {
        let layout = compute_popover(
            517.0,
            1.0,
            work(0, 0, 1920, 1040),
            (100, 100, 1100, 878),
            (0, 0),
        );
        assert_eq!(layout.width, 480);
        assert_eq!(layout.height, 517);
        assert_eq!(layout.x, 410);
        assert_eq!(layout.y, 299);
    }

    #[test]
    fn shrinks_to_fit_small_work_area() {
        let layout = compute_popover(
            590.0,
            1.5,
            work(0, 0, 1366, 728),
            (0, 0, 1366, 728),
            (16, 16),
        );
        let margin = (POPOVER_MARGIN * 1.5).round() as i32;
        assert!(layout.x >= margin);
        assert!(layout.y >= margin);
        assert!(layout.x + layout.width as i32 + 16 <= 1366 - margin);
        assert!(layout.y + layout.height as i32 + 16 <= 728 - margin);
    }

    #[test]
    fn keeps_inside_negative_origin_monitor() {
        let layout = compute_popover(
            517.0,
            1.0,
            work(-1920, 0, 1920, 1040),
            (-1500, 100, 1100, 878),
            (0, 0),
        );
        assert_eq!(layout.x, -1500 + (1100 - 480) / 2);
        assert!(layout.y >= 10);
        assert!(layout.y + layout.height as i32 <= 1030);
    }

    #[test]
    fn avoids_covering_title_bar_when_space_allows() {
        let layout = compute_popover(
            517.0,
            1.0,
            work(0, 0, 1920, 1040),
            (100, 100, 480, 420),
            (0, 0),
        );
        assert_eq!(layout.y, 138);
    }

    #[test]
    fn clamps_extreme_content_heights() {
        let work = work(0, 0, 1920, 1040);
        let short = compute_popover(10.0, 1.0, work, (100, 100, 1100, 878), (0, 0));
        assert_eq!(short.height, 360);
        let tall = compute_popover(5000.0, 1.0, work, (100, 100, 1100, 878), (0, 0));
        assert_eq!(tall.height, 1020);
    }

    #[test]
    fn toggles_an_open_popover_closed() {
        assert_eq!(open_action(true, true, true, false), OpenAction::Hide);
        assert_eq!(open_action(true, true, false, false), OpenAction::Hide);
    }

    #[test]
    fn blur_guard_blocks_a_raced_gear_click_before_lookup() {
        assert_eq!(open_action(true, false, true, true), OpenAction::Ignore);
        assert_eq!(open_action(false, false, true, true), OpenAction::Ignore);
        assert_eq!(open_action(false, false, true, false), OpenAction::Create);
    }

    #[test]
    fn stale_hidden_window_waits_for_destroy_before_reopen() {
        assert_eq!(open_action(true, false, false, false), OpenAction::Reopen);
        assert_eq!(open_action(true, false, true, false), OpenAction::Reopen);
    }

    #[test]
    fn missing_window_creates_popover() {
        assert_eq!(open_action(false, false, false, false), OpenAction::Create);
    }

    #[test]
    fn settings_background_matches_the_first_paint_tokens() {
        assert_eq!(settings_background(false), Color(255, 255, 255, 255));
        assert_eq!(settings_background(true), Color(21, 21, 23, 255));
    }

    #[test]
    fn open_gate_retries_once_after_current_open() {
        let mut gate = OpenGate::default();
        assert!(gate.arrive());
        assert!(!gate.arrive());
        assert!(gate.complete(true));
        assert!(gate.opening);
        assert!(!gate.complete(true));
        assert!(!gate.opening);
    }

    #[test]
    fn open_gate_reopens_after_an_unretried_completion() {
        let mut gate = OpenGate::default();
        assert!(gate.arrive());
        assert!(!gate.complete(false));
        assert!(!gate.opening);
        assert!(gate.arrive());
        assert!(gate.opening);
    }

    #[test]
    fn open_gate_consumes_retry_when_retry_is_not_allowed() {
        let mut gate = OpenGate::default();
        assert!(gate.arrive());
        assert!(!gate.arrive());
        assert!(!gate.complete(false));
        assert!(!gate.opening);
        assert!(!gate.retry);
        assert!(gate.arrive());
        assert!(gate.opening);
    }
}
