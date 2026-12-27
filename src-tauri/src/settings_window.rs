use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tauri::{AppHandle, Manager, PhysicalSize, WebviewUrl, WebviewWindowBuilder};

use crate::constants::{
    APP_NAME, SETTINGS_HEIGHT, SETTINGS_PAGE, SETTINGS_WIDTH, SETTINGS_WINDOW,
};
use crate::window;

static OPENING: AtomicBool = AtomicBool::new(false);
const REVEAL_FALLBACK_MS: u64 = 1500;
const MIN_SIDE: f64 = 360.0;
const MAX_WIDTH: f64 = 800.0;
const MAX_HEIGHT: f64 = 1200.0;
const MIN_SCALE: f64 = 0.5;
const MAX_SCALE: f64 = 4.0;

pub fn open(app: &AppHandle) {
    if let Some(win) = app.get_webview_window(SETTINGS_WINDOW) {
        window::reveal(&win);
        return;
    }
    if OPENING.swap(true, Ordering::SeqCst) {
        return;
    }

    let handle = app.clone();
    // Creating a webview from the main thread inside callbacks can deadlock on Windows.
    std::thread::spawn(move || {
        if handle.get_webview_window(SETTINGS_WINDOW).is_none() {
            let built = WebviewWindowBuilder::new(
                &handle,
                SETTINGS_WINDOW,
                WebviewUrl::App(SETTINGS_PAGE.into()),
            )
            .title(APP_NAME)
            .inner_size(SETTINGS_WIDTH, SETTINGS_HEIGHT)
            .resizable(false)
            .maximizable(false)
            .minimizable(false)
            .decorations(false)
            .shadow(true)
            .center()
            .visible(false)
            .build();
            match built {
                Ok(_) => spawn_reveal_fallback(handle.clone()),
                Err(err) => eprintln!("failed to open settings window: {err}"),
            }
        }
        OPENING.store(false, Ordering::SeqCst);
    });
}

pub fn sync_theme(app: &AppHandle) {
    if let Some(win) = app.get_webview_window(SETTINGS_WINDOW) {
        let script = format!(
            "window.__dscSetTheme && window.__dscSetTheme({});",
            window::current_dark()
        );
        let _ = win.eval(script);
    }
}

/// Resize and show the window using the page-reported height in CSS pixels.
pub fn fit(app: &AppHandle, height: f64, scale: f64) -> Result<(), String> {
    let win = app
        .get_webview_window(SETTINGS_WINDOW)
        .ok_or_else(|| "settings window not found".to_string())?;
    let scale = if scale.is_finite() && (MIN_SCALE..=MAX_SCALE).contains(&scale) {
        scale
    } else {
        win.scale_factor().map_err(|err| err.to_string())?
    };
    let width = (SETTINGS_WIDTH.clamp(MIN_SIDE, MAX_WIDTH) * scale).round() as u32;
    let height = (height.clamp(MIN_SIDE, MAX_HEIGHT) * scale).round() as u32;

    win.set_size(PhysicalSize::new(width, height))
        .map_err(|err| err.to_string())?;
    let _ = win.center();
    window::reveal(&win);
    Ok(())
}

fn spawn_reveal_fallback(handle: AppHandle) {
    // Show the window even if the page fails to report its fitted size.
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(REVEAL_FALLBACK_MS));
        if let Some(win) = handle.get_webview_window(SETTINGS_WINDOW) {
            if !win.is_visible().unwrap_or(true) {
                let _ = win.center();
                window::reveal(&win);
            }
        }
    });
}
