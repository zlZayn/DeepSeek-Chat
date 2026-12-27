use tauri::{AppHandle, Monitor, PhysicalPosition, PhysicalSize, WebviewWindow};

use crate::constants::{DEFAULT_HEIGHT, DEFAULT_WIDTH, MIN_HEIGHT, MIN_WIDTH};
use crate::settings::WindowGeometry;

const WORK_AREA_RATIO: f64 = 0.94;
const FALLBACK_POSITION: i32 = 100;

/// Physical window bounds used for placement on a monitor work area.
#[derive(Clone, Copy)]
pub struct Placement {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl Placement {
    pub fn apply(self, win: &WebviewWindow) {
        let _ = win.set_size(PhysicalSize::new(self.width, self.height));
        let _ = win.set_position(PhysicalPosition::new(self.x, self.y));
    }
}

fn work_area(monitor: &Monitor) -> (i32, i32, u32, u32) {
    let area = monitor.work_area();
    (
        area.position.x,
        area.position.y,
        area.size.width,
        area.size.height,
    )
}

fn covers(monitor: &Monitor, x: i32, y: i32) -> bool {
    let position = monitor.position();
    let size = monitor.size();
    x >= position.x
        && x < position.x + size.width as i32
        && y >= position.y
        && y < position.y + size.height as i32
}

/// First launch (or reset geometry): fit the default size into the primary work area and center it.
pub fn initial(app: &AppHandle) -> Placement {
    let monitor = app
        .primary_monitor()
        .ok()
        .flatten()
        .or_else(|| app.available_monitors().ok()?.into_iter().next());
    let Some(monitor) = monitor else {
        return Placement {
            x: FALLBACK_POSITION,
            y: FALLBACK_POSITION,
            width: (MIN_WIDTH as f64 * 1.4) as u32,
            height: (MIN_HEIGHT as f64 * 1.5) as u32,
        };
    };

    let (wx, wy, ww, wh) = work_area(&monitor);
    let scale = monitor.scale_factor();
    let fit = |desired: f64, available: u32, min: u32| -> u32 {
        let desired = (desired * scale).round() as u32;
        let max = ((available as f64) * WORK_AREA_RATIO).round() as u32;
        desired.min(max.max(min.min(available))).min(available)
    };
    let width = fit(DEFAULT_WIDTH, ww, MIN_WIDTH);
    let height = fit(DEFAULT_HEIGHT, wh, MIN_HEIGHT);
    Placement {
        x: wx + (ww.saturating_sub(width) / 2) as i32,
        y: wy + (wh.saturating_sub(height) / 2) as i32,
        width,
        height,
    }
}

/// Keep a remembered window reachable even after monitors or resolution change.
pub fn clamp(app: &AppHandle, geometry: WindowGeometry) -> Placement {
    let monitors = app.available_monitors().unwrap_or_default();
    let primary = app.primary_monitor().ok().flatten();
    let center_x = geometry.x.saturating_add((geometry.width / 2) as i32);
    let center_y = geometry.y.saturating_add((geometry.height / 2) as i32);
    let monitor = monitors
        .iter()
        .find(|monitor| covers(monitor, center_x, center_y))
        .or(primary.as_ref())
        .or_else(|| monitors.first());

    let Some(monitor) = monitor else {
        return Placement {
            x: geometry.x,
            y: geometry.y,
            width: geometry.width,
            height: geometry.height,
        };
    };

    let (wx, wy, ww, wh) = work_area(monitor);
    let width = geometry.width.clamp(MIN_WIDTH.min(ww), ww);
    let height = geometry.height.clamp(MIN_HEIGHT.min(wh), wh);
    let max_x = wx + (ww as i32 - width as i32).max(0);
    let max_y = wy + (wh as i32 - height as i32).max(0);
    Placement {
        x: geometry.x.clamp(wx, max_x.max(wx)),
        y: geometry.y.clamp(wy, max_y.max(wy)),
        width,
        height,
    }
}

/// Pull a visible window back in range when it is summoned after display changes.
pub fn clamp_visible(app: &AppHandle, win: &WebviewWindow) {
    if win.is_minimized().unwrap_or(false) || win.is_maximized().unwrap_or(false) {
        return;
    }
    let (Ok(position), Ok(size)) = (win.outer_position(), win.inner_size()) else {
        return;
    };
    let current = WindowGeometry {
        x: position.x,
        y: position.y,
        width: size.width,
        height: size.height,
    };
    let target = clamp(app, current);
    if (target.x, target.y, target.width, target.height)
        != (current.x, current.y, current.width, current.height)
    {
        target.apply(win);
    }
}

/// Snapshot the restorable bounds; minimized and maximized states keep the previous normal bounds.
pub fn capture(win: &WebviewWindow) -> Option<WindowGeometry> {
    if win.is_minimized().unwrap_or(false) || win.is_maximized().unwrap_or(false) {
        return None;
    }
    let (Ok(position), Ok(size)) = (win.outer_position(), win.inner_size()) else {
        return None;
    };
    (size.width >= MIN_WIDTH && size.height >= MIN_HEIGHT).then_some(WindowGeometry {
        x: position.x,
        y: position.y,
        width: size.width,
        height: size.height,
    })
}
