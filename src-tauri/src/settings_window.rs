use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;
use std::time::Instant;

use tauri::{
    AppHandle, LogicalPosition, LogicalSize, Manager, PhysicalPosition, PhysicalSize,
    WebviewBuilder, WebviewUrl, Window, WindowBuilder, WindowEvent,
};

use crate::constants::{
    APP_NAME, SETTINGS_HEIGHT, SETTINGS_PAGE, SETTINGS_WIDTH, SETTINGS_WINDOW, TOP_BAR_HEIGHT,
};
use crate::window;

static OPENING: AtomicBool = AtomicBool::new(false);
static PRESENTED: AtomicBool = AtomicBool::new(false);
static WANTED: AtomicBool = AtomicBool::new(false);
static REVEAL: AtomicU64 = AtomicU64::new(0);
static BLUR_HIDDEN: Mutex<Option<Instant>> = Mutex::new(None);
const REVEAL_FALLBACK_MS: u64 = 1500;
const BLUR_HIDE_DELAY_MS: u64 = 160;
const REOPEN_GUARD_MS: u64 = 300;
const POPOVER_MARGIN: f64 = 10.0;
const POPOVER_GAP: f64 = 6.0;
const MIN_SIDE: f64 = 360.0;
const MAX_WIDTH: f64 = 800.0;
const MAX_HEIGHT: f64 = 1200.0;
const MIN_SCALE: f64 = 0.5;
const MAX_SCALE: f64 = 4.0;

pub fn open(app: &AppHandle) {
    window::ensure_visible(app);
    if window::main_window(app).is_none() {
        return;
    }

    if let Some(win) = app.get_window(SETTINGS_WINDOW) {
        if WANTED.load(Ordering::SeqCst) {
            hide(app);
            return;
        }
        let just_blurred = BLUR_HIDDEN
            .lock()
            .ok()
            .and_then(|at| *at)
            .is_some_and(|at| at.elapsed() < Duration::from_millis(REOPEN_GUARD_MS));
        if just_blurred {
            clear_blur_mark();
            return;
        }
        WANTED.store(true, Ordering::SeqCst);
        REVEAL.fetch_add(1, Ordering::SeqCst);
        reveal(app, &win);
        return;
    }
    if OPENING.swap(true, Ordering::SeqCst) {
        return;
    }
    WANTED.store(true, Ordering::SeqCst);
    REVEAL.fetch_add(1, Ordering::SeqCst);

    let handle = app.clone();
    // Creating a webview from the main thread inside callbacks can deadlock on Windows.
    std::thread::spawn(move || {
        if WANTED.load(Ordering::SeqCst) && handle.get_window(SETTINGS_WINDOW).is_none() {
            match create(&handle) {
                Ok(()) => spawn_reveal_fallback(handle.clone()),
                Err(err) => eprintln!("failed to open settings window: {err}"),
            }
        }
        OPENING.store(false, Ordering::SeqCst);
    });
}

fn create(app: &AppHandle) -> tauri::Result<()> {
    let Some(main) = window::main_window(app) else {
        return Ok(());
    };
    PRESENTED.store(false, Ordering::SeqCst);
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
        _ => {}
    });
    win.add_child(
        WebviewBuilder::new(SETTINGS_WINDOW, WebviewUrl::App(SETTINGS_PAGE.into())),
        LogicalPosition::new(0.0, 0.0),
        LogicalSize::new(SETTINGS_WIDTH, SETTINGS_HEIGHT),
    )?;
    Ok(())
}

/// Withdraw the popover when the main window hides or minimizes.
pub fn hide(app: &AppHandle) {
    WANTED.store(false, Ordering::SeqCst);
    REVEAL.fetch_add(1, Ordering::SeqCst);
    clear_blur_mark();
    if let Some(win) = app.get_window(SETTINGS_WINDOW) {
        let _ = win.hide();
    }
}

pub fn sync_theme(app: &AppHandle) {
    if let Some(webview) = app.get_webview(SETTINGS_WINDOW) {
        let script = format!(
            "window.__dscSetTheme && window.__dscSetTheme({});",
            window::current_dark()
        );
        let _ = webview.eval(script);
    }
}

/// Resize and show the popover using the page-reported height in CSS pixels.
pub fn fit(app: &AppHandle, height: f64, scale: f64) -> Result<(), String> {
    let win = app
        .get_window(SETTINGS_WINDOW)
        .ok_or_else(|| "settings window not found".to_string())?;
    let scale = if scale.is_finite() && (MIN_SCALE..=MAX_SCALE).contains(&scale) {
        scale
    } else {
        win.scale_factor().map_err(|err| err.to_string())?
    };
    let height = height.clamp(MIN_SIDE, MAX_HEIGHT);
    let width = (SETTINGS_WIDTH.clamp(MIN_SIDE, MAX_WIDTH) * scale).round() as u32;
    let height_px = (height * scale).round() as u32;

    win.set_size(PhysicalSize::new(width, height_px))
        .map_err(|err| err.to_string())?;
    sync_webview(app);
    place(app, &win);
    let main_visible = window::main_window(app)
        .map(|main| main.is_visible().unwrap_or(false))
        .unwrap_or(false);
    if !win.is_visible().unwrap_or(false) && WANTED.load(Ordering::SeqCst) && main_visible {
        present(app, &win);
    }
    Ok(())
}

fn reveal(app: &AppHandle, win: &Window) {
    place(app, win);
    present(app, win);
    if let Some(webview) = app.get_webview(SETTINGS_WINDOW) {
        let _ = webview.eval("window.__dscRefresh && window.__dscRefresh();");
    }
}

fn present(app: &AppHandle, win: &Window) {
    PRESENTED.store(true, Ordering::SeqCst);
    clear_blur_mark();
    window::reveal(win);
    if let Some(webview) = app.get_webview(SETTINGS_WINDOW) {
        let _ = webview.set_focus();
    }
}

/// Anchor the popover below the title bar at the window's right edge, clamped on screen.
fn place(app: &AppHandle, win: &Window) {
    let Some(main) = window::main_window(app) else {
        return;
    };
    let (Ok(scale), Ok(size), Ok(position), Ok(main_size)) = (
        main.scale_factor(),
        win.inner_size(),
        main.outer_position(),
        main.outer_size(),
    ) else {
        return;
    };
    let bar = (TOP_BAR_HEIGHT as f64 * scale).round() as i32;
    let margin = (POPOVER_MARGIN * scale).round() as i32;
    let gap = (POPOVER_GAP * scale).round() as i32;
    let mut x = position.x + main_size.width as i32 - size.width as i32 - margin;
    let mut y = position.y + bar + gap;

    if let Ok(Some(monitor)) = main.current_monitor() {
        let area = monitor.work_area();
        let left = area.position.x;
        let top = area.position.y;
        let right = left + area.size.width as i32 - size.width as i32;
        let bottom = top + area.size.height as i32 - size.height as i32;
        x = x.clamp(left, right.max(left));
        y = y.clamp(top, bottom.max(top));
    }
    let _ = win.set_position(PhysicalPosition::new(x, y));
}

fn sync_webview(app: &AppHandle) {
    let Some(win) = app.get_window(SETTINGS_WINDOW) else {
        return;
    };
    let (Ok(scale), Ok(size)) = (win.scale_factor(), win.inner_size()) else {
        return;
    };
    if let Some(webview) = app.get_webview(SETTINGS_WINDOW) {
        let _ = webview.set_size(LogicalSize::new(
            size.width as f64 / scale,
            size.height as f64 / scale,
        ));
    }
}

fn schedule_blur_hide(app: AppHandle) {
    let generation = REVEAL.load(Ordering::SeqCst);
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(BLUR_HIDE_DELAY_MS));
        if REVEAL.load(Ordering::SeqCst) != generation {
            return;
        }
        if let Some(win) = app.get_window(SETTINGS_WINDOW) {
            if win.is_visible().unwrap_or(false) && !win.is_focused().unwrap_or(false) {
                WANTED.store(false, Ordering::SeqCst);
                if let Ok(mut at) = BLUR_HIDDEN.lock() {
                    *at = Some(Instant::now());
                }
                REVEAL.fetch_add(1, Ordering::SeqCst);
                let _ = win.hide();
            }
        }
    });
}

fn spawn_reveal_fallback(handle: AppHandle) {
    // Show the popover even if the page fails to report its fitted size.
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(REVEAL_FALLBACK_MS));
        let Some(win) = handle.get_window(SETTINGS_WINDOW) else {
            return;
        };
        let main_visible = window::main_window(&handle)
            .map(|main| main.is_visible().unwrap_or(false))
            .unwrap_or(false);
        if main_visible
            && WANTED.load(Ordering::SeqCst)
            && !PRESENTED.load(Ordering::SeqCst)
            && !win.is_visible().unwrap_or(true)
        {
            place(&handle, &win);
            present(&handle, &win);
        }
    });
}

fn clear_blur_mark() {
    if let Ok(mut at) = BLUR_HIDDEN.lock() {
        *at = None;
    }
}
