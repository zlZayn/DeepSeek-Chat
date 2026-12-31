use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use tauri::webview::DownloadEvent;
use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize};
use url::Url;

use crate::constants::{action, DOWNLOADS_WEBVIEW, MAIN_WINDOW, TOP_BAR_HEIGHT};
use crate::i18n;
use crate::language::Language;
use crate::settings::AppState;

const MAX_PENDING_DOWNLOADS: usize = 32;
#[cfg(any(target_os = "windows", test))]
const MAX_SETTLED_DOWNLOADS: usize = 32;
const MAX_COMPLETED_DOWNLOADS: usize = 16;
const MAX_OVERLAY_QUEUE: usize = 32;
const COMPLETED_TTL: std::time::Duration = std::time::Duration::from_secs(600);
const SETTLED_TTL: std::time::Duration = std::time::Duration::from_secs(30);
const OVERLAY_WIDTH: f64 = 412.0;
const OVERLAY_TOP_PAD: f64 = 26.0;
const OVERLAY_BOTTOM_PAD: f64 = 26.0;
const OVERLAY_MAX_CONTENT: f64 = 320.0;
const OVERLAY_MIN_CONTENT: f64 = 56.0;
static OVERLAY_HEIGHT_BITS: AtomicU64 = AtomicU64::new(0);
static OVERLAY_DPR_BITS: AtomicU64 = AtomicU64::new(0);
struct OverlayState {
    ready: bool,
    queue: Vec<String>,
}

static OVERLAY_STATE: Mutex<OverlayState> = Mutex::new(OverlayState {
    ready: false,
    queue: Vec::new(),
});
#[cfg(any(target_os = "windows", test))]
const WATCH_STABLE_POLLS: u8 = 3;
#[cfg(any(target_os = "windows", test))]
const WATCH_START_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(120);
#[cfg(any(target_os = "windows", test))]
const WATCH_STALL_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(300);
#[cfg(target_os = "windows")]
const WATCH_FINISHED_GRACE: std::time::Duration = std::time::Duration::from_millis(500);

struct PendingDownload {
    #[cfg_attr(not(any(target_os = "windows", test)), allow(dead_code))]
    id: u64,
    url: String,
    path: PathBuf,
}

struct CompletedDownload {
    path: PathBuf,
    open_token: String,
    completed_at: std::time::Instant,
}

struct SettledDownload {
    id: u64,
    url: String,
    path: PathBuf,
    settled_at: std::time::Instant,
    failed: bool,
}

enum FinishedClaim {
    Entry(PendingDownload),
    Duplicate,
    Unknown,
}

#[derive(Default)]
struct DownloadTracker {
    next_id: u64,
    pending: Vec<PendingDownload>,
    settled: Vec<SettledDownload>,
    completed: Vec<CompletedDownload>,
}

impl DownloadTracker {
    fn begin(&mut self, url: &str, path: &Path) -> u64 {
        self.next_id = self.next_id.wrapping_add(1);
        let id = self.next_id;
        self.pending.push(PendingDownload {
            id,
            url: url.to_string(),
            path: path.to_path_buf(),
        });
        if self.pending.len() > MAX_PENDING_DOWNLOADS {
            self.pending.remove(0);
        }
        id
    }

    #[cfg(test)]
    fn take_by_url(&mut self, url: &str) -> Option<PendingDownload> {
        let index = self.pending.iter().position(|entry| entry.url == url)?;
        Some(self.pending.remove(index))
    }

    #[cfg(any(target_os = "windows", test))]
    fn take_by_id(&mut self, id: u64) -> Option<PendingDownload> {
        let index = self.pending.iter().position(|entry| entry.id == id)?;
        Some(self.pending.remove(index))
    }

    #[cfg(any(target_os = "windows", test))]
    fn contains(&self, id: u64) -> bool {
        self.pending.iter().any(|entry| entry.id == id)
    }

    fn prune_settled(&mut self) {
        let now = std::time::Instant::now();
        self.settled
            .retain(|entry| now.duration_since(entry.settled_at) < SETTLED_TTL);
    }

    #[cfg(any(target_os = "windows", test))]
    fn remember_settled(&mut self, entry: &PendingDownload, failed: bool) {
        self.prune_settled();
        self.settled.push(SettledDownload {
            id: entry.id,
            url: entry.url.clone(),
            path: entry.path.clone(),
            settled_at: std::time::Instant::now(),
            failed,
        });
        if self.settled.len() > MAX_SETTLED_DOWNLOADS {
            self.settled.remove(0);
        }
    }

    #[cfg(any(target_os = "windows", test))]
    fn settle_by_id(&mut self, id: u64, failed: bool) -> Option<PendingDownload> {
        let entry = self.take_by_id(id)?;
        self.remember_settled(&entry, failed);
        Some(entry)
    }

    fn claim_finished(&mut self, url: &str, path: Option<&Path>, success: bool) -> FinishedClaim {
        self.prune_settled();
        if let Some(path) = path {
            if let Some(index) = self
                .pending
                .iter()
                .position(|entry| entry.url == url && paths_match(&entry.path, path))
            {
                return FinishedClaim::Entry(self.pending.remove(index));
            }
            if let Some(index) = self
                .settled
                .iter()
                .position(|entry| entry.url == url && paths_match(&entry.path, path))
            {
                let settled = self.settled.remove(index);
                return if success && settled.failed {
                    FinishedClaim::Entry(PendingDownload {
                        id: settled.id,
                        url: settled.url,
                        path: settled.path,
                    })
                } else {
                    FinishedClaim::Duplicate
                };
            }
        }
        let pending_index = self
            .pending
            .iter()
            .enumerate()
            .filter(|(_, entry)| entry.url == url)
            .min_by_key(|(_, entry)| entry.id)
            .map(|(index, _)| index);
        let settled_index = self
            .settled
            .iter()
            .enumerate()
            .filter(|(_, entry)| entry.url == url)
            .min_by_key(|(_, entry)| entry.id)
            .map(|(index, _)| index);
        match (pending_index, settled_index) {
            (Some(pending), Some(settled)) => {
                if self.pending[pending].id < self.settled[settled].id {
                    FinishedClaim::Entry(self.pending.remove(pending))
                } else if success && self.settled[settled].failed {
                    let settled = self.settled.remove(settled);
                    FinishedClaim::Entry(PendingDownload {
                        id: settled.id,
                        url: settled.url,
                        path: settled.path,
                    })
                } else {
                    self.settled.remove(settled);
                    FinishedClaim::Duplicate
                }
            }
            (Some(pending), None) => FinishedClaim::Entry(self.pending.remove(pending)),
            (None, Some(settled)) => {
                let settled = self.settled.remove(settled);
                if success && settled.failed {
                    FinishedClaim::Entry(PendingDownload {
                        id: settled.id,
                        url: settled.url,
                        path: settled.path,
                    })
                } else {
                    FinishedClaim::Duplicate
                }
            }
            (None, None) => FinishedClaim::Unknown,
        }
    }

    fn prune_completed(&mut self) {
        let now = std::time::Instant::now();
        self.completed
            .retain(|entry| now.duration_since(entry.completed_at) < COMPLETED_TTL);
    }

    fn record_completed(&mut self, path: &Path) -> String {
        self.prune_completed();
        let open_token = random_token();
        self.completed.push(CompletedDownload {
            path: path.to_path_buf(),
            open_token: open_token.clone(),
            completed_at: std::time::Instant::now(),
        });
        if self.completed.len() > MAX_COMPLETED_DOWNLOADS {
            self.completed.remove(0);
        }
        open_token
    }

    fn take_completed(&mut self, token: &str) -> Option<PathBuf> {
        self.prune_completed();
        let index = self
            .completed
            .iter()
            .position(|entry| entry.open_token == token)?;
        let entry = &mut self.completed[index];
        entry.open_token.clear();
        Some(entry.path.clone())
    }
}

static TRACKER: Mutex<DownloadTracker> = Mutex::new(DownloadTracker {
    next_id: 0,
    pending: Vec::new(),
    settled: Vec::new(),
    completed: Vec::new(),
});

fn tracker() -> std::sync::MutexGuard<'static, DownloadTracker> {
    TRACKER.lock().unwrap_or_else(|err| err.into_inner())
}

/// Downloads currently in flight; idle reclaim waits until none remain.
pub fn has_active() -> bool {
    !tracker().pending.is_empty()
}

/// A fresh main webview means any previous in-flight download is gone.
pub fn reset_state() {
    OVERLAY_HEIGHT_BITS.store(0, Ordering::SeqCst);
    OVERLAY_DPR_BITS.store(0, Ordering::SeqCst);
    let mut overlay = overlay_state();
    overlay.ready = false;
    overlay.queue.clear();
    let mut ledger = tracker();
    ledger.pending.clear();
    ledger.settled.clear();
    ledger.completed.clear();
}

/// The overlay page calls this once its scripts have installed the notice globals.
pub fn overlay_ready(app: &AppHandle) {
    let mut overlay = overlay_state();
    overlay.ready = true;
    let pending = std::mem::take(&mut overlay.queue);
    for script in pending {
        eval_overlay_now(app, script);
    }
}

fn overlay_state() -> std::sync::MutexGuard<'static, OverlayState> {
    OVERLAY_STATE.lock().unwrap_or_else(|err| err.into_inner())
}

fn eval_overlay(app: &AppHandle, script: String) {
    let mut overlay = overlay_state();
    if !overlay.ready {
        if overlay.queue.len() >= MAX_OVERLAY_QUEUE {
            overlay.queue.remove(0);
        }
        overlay.queue.push(script);
        return;
    }
    eval_overlay_now(app, script);
}

fn eval_overlay_now(app: &AppHandle, script: String) {
    if let Some(webview) = app.get_webview(DOWNLOADS_WEBVIEW) {
        if let Err(err) = webview.eval(script) {
            crate::diag::error(format!("failed to update downloads overlay: {err}"));
        }
    }
}

fn claim_finished(url: &str, path: Option<&Path>, success: bool) -> FinishedClaim {
    let mut ledger = tracker();
    ledger.claim_finished(url, path, success)
}

fn paths_match(left: &Path, right: &Path) -> bool {
    if left == right {
        return true;
    }
    if let (Ok(left), Ok(right)) = (fs::canonicalize(left), fs::canonicalize(right)) {
        return left == right;
    }
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    {
        left.to_string_lossy()
            .eq_ignore_ascii_case(&right.to_string_lossy())
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        false
    }
}

fn random_token() -> String {
    use std::hash::{BuildHasher, Hasher};
    use std::time::{SystemTime, UNIX_EPOCH};

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let mut token = String::with_capacity(32);
    for round in 0..2u64 {
        let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
        hasher.write_u128(nanos);
        hasher.write_u64(round);
        token.push_str(&format!("{:016x}", hasher.finish()));
    }
    token
}

pub fn handle_event(app: &AppHandle, event: DownloadEvent<'_>) -> bool {
    match event {
        DownloadEvent::Requested { url, destination } => {
            let dir = configured_dir(app).or_else(|| {
                destination
                    .parent()
                    .filter(|parent| parent.is_dir())
                    .map(|parent| parent.to_path_buf())
            });
            if let (Some(dir), Some(name)) =
                (dir, destination.file_name().map(|name| name.to_os_string()))
            {
                *destination = unique_path(&dir, &name);
            }
            let id = tracker().begin(url.as_str(), destination);
            let language = app.state::<AppState>().snapshot().language;
            announce_started(app, language, id, destination);
            start_watch(app.clone(), id, destination.clone());
            true
        }
        DownloadEvent::Finished { url, path, success } => {
            if let FinishedClaim::Entry(entry) =
                claim_finished(url.as_str(), path.as_deref(), success)
            {
                let id = entry.id;
                let path = path.or(Some(entry.path));
                let language = app.state::<AppState>().snapshot().language;
                if success {
                    announce_done(app, language, id, path.as_deref());
                    if let Some(path) = path.as_ref() {
                        crate::diag::info(format!("downloaded: {}", path.display()));
                    }
                } else {
                    let name = url
                        .path_segments()
                        .and_then(|mut segments| segments.next_back())
                        .unwrap_or("");
                    announce_failed(app, language, id, name, url.as_str());
                }
            }
            true
        }
        _ => true,
    }
}

fn file_parts(path: &Path) -> (String, String) {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let folder = display_folder(path);
    (name, folder)
}

fn display_folder(path: &Path) -> String {
    let Some(folder) = path.parent() else {
        return String::new();
    };
    let names: Vec<String> = folder
        .components()
        .filter_map(|component| match component {
            std::path::Component::Normal(name) => Some(name.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect();
    if names.is_empty() {
        return folder.display().to_string();
    }
    if names.len() <= 2 {
        return folder.display().to_string();
    }
    let separator = std::path::MAIN_SEPARATOR.to_string();
    format!(
        "…{}{}",
        std::path::MAIN_SEPARATOR,
        names[names.len() - 3..].join(&separator)
    )
}

fn extension_for(name: &str) -> String {
    Path::new(name)
        .extension()
        .map(|ext| ext.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default()
}

fn base_payload(
    id: u64,
    state: &str,
    name: &str,
    folder: &str,
    announce: &str,
) -> serde_json::Value {
    serde_json::json!({
        "id": id,
        "state": state,
        "name": name,
        "folder": folder,
        "ext": extension_for(name),
        "announce": announce,
    })
}

fn announce_started(app: &AppHandle, language: Language, id: u64, path: &Path) {
    let (name, folder) = file_parts(path);
    let announce = i18n::download_started(language, &name, &folder);
    let payload = base_payload(id, "downloading", &name, &folder, &announce);
    emit_notice(app, payload);
}

fn announce_done(app: &AppHandle, language: Language, id: u64, path: Option<&Path>) {
    let (name, folder) = match path {
        Some(path) => file_parts(path),
        None => (String::new(), String::new()),
    };
    let announce = i18n::download_done(language, &name, &folder);
    let mut payload = base_payload(id, "done", &name, &folder, &announce);
    let mut icon_path = None;
    if let Some(path) = path {
        let open_token = {
            let mut ledger = tracker();
            ledger.record_completed(path)
        };
        payload["actions"] = serde_json::json!({ "open": open_token });
        icon_path = Some(path);
    }
    emit_notice(app, payload);
    if let Some(path) = icon_path {
        request_icon(app, id, path);
    }
}

fn announce_failed(app: &AppHandle, language: Language, id: u64, name: &str, url: &str) {
    let announce = i18n::download_failed(language, name);
    let payload = base_payload(id, "failed", name, "", &announce);
    emit_notice(app, payload);
    crate::diag::error(format!("download failed: {url}"));
}

fn emit_notice(app: &AppHandle, payload: serde_json::Value) {
    ensure_overlay_visible(app);
    let script = format!("window.__dscDownloadNotice && window.__dscDownloadNotice({payload});");
    eval_overlay(app, script);
}

fn ensure_overlay_visible(app: &AppHandle) {
    if f64::from_bits(OVERLAY_HEIGHT_BITS.load(Ordering::SeqCst)) <= 0.0 {
        OVERLAY_HEIGHT_BITS.store(OVERLAY_MIN_CONTENT.to_bits(), Ordering::SeqCst);
        layout_overlay(app);
    }
}

fn request_icon(app: &AppHandle, id: u64, path: &Path) {
    let handle = app.clone();
    crate::file_icon::request(app, path.to_path_buf(), move |icon| {
        let Some(icon) = icon else {
            return;
        };
        let script = format!(
            "window.__dscDownloadNoticeIcon && window.__dscDownloadNoticeIcon({}, {});",
            serde_json::json!(id),
            serde_json::json!(icon)
        );
        eval_overlay(&handle, script);
    });
}

pub fn dispatch_action(name: &str, url: &Url) -> bool {
    if name != action::OPEN_DOWNLOAD {
        return false;
    }
    if let Some(token) = action_token(url) {
        let path = {
            let mut ledger = tracker();
            ledger.take_completed(&token)
        };
        if let Some(path) = path {
            std::thread::spawn(move || {
                if let Err(err) = open_downloaded_file(&path) {
                    crate::diag::error(format!("failed to open downloaded file: {err}"));
                }
            });
        }
    }
    true
}

fn action_token(url: &Url) -> Option<String> {
    let mut tokens = url
        .query_pairs()
        .filter(|(key, _)| key == "token")
        .map(|(_, value)| value);
    let token = tokens.next()?;
    if tokens.next().is_some() || !valid_token(&token) {
        return None;
    }
    Some(token.into_owned())
}

fn valid_token(token: &str) -> bool {
    !token.is_empty() && token.len() <= 64 && token.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn open_downloaded_file(path: &Path) -> Result<(), String> {
    if !path.is_file() {
        return Err("file is unavailable".into());
    }
    open::that_detached(path).map_err(|err| err.to_string())
}

/// Open the configured download directory (or the platform default) from the titlebar button.
pub fn open_download_folder(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let dir = configured_dir(&app).or_else(|| app.path().download_dir().ok());
        let Some(dir) = dir else {
            crate::diag::error("download folder is unavailable");
            return;
        };
        let _ = fs::create_dir_all(&dir);
        if !dir.is_dir() {
            crate::diag::error(format!("download folder is unavailable: {}", dir.display()));
            return;
        }
        if let Err(err) = open::that_detached(&dir) {
            crate::diag::error(format!("failed to open download folder: {err}"));
        }
    });
}

/// Download directory shown in the titlebar button tooltip.
pub fn download_folder_label(app: &AppHandle) -> String {
    if let Some(raw) = app.state::<AppState>().snapshot().download_dir {
        let path = PathBuf::from(raw);
        if path.is_absolute() {
            return path.display().to_string();
        }
    }
    app.path()
        .download_dir()
        .map(|path| path.display().to_string())
        .unwrap_or_default()
}

/// The local overlay page reports its CSS stack height and device pixel ratio; zero hides it.
pub fn resize_overlay(app: &AppHandle, height: f64, dpr: f64) {
    let content = if height.is_finite() {
        height.clamp(0.0, OVERLAY_MAX_CONTENT)
    } else {
        0.0
    };
    if dpr.is_finite() && (0.5..=4.0).contains(&dpr) {
        OVERLAY_DPR_BITS.store(dpr.to_bits(), Ordering::SeqCst);
    }
    OVERLAY_HEIGHT_BITS.store(content.to_bits(), Ordering::SeqCst);
    layout_overlay(app);
}

pub fn layout_overlay(app: &AppHandle) {
    let Some(win) = app.get_window(MAIN_WINDOW) else {
        return;
    };
    let (Ok(scale), Ok(inner)) = (win.scale_factor(), win.inner_size()) else {
        return;
    };
    if scale <= 0.0 {
        return;
    }
    // Lay out in physical pixels using the overlay's own DPR: WebView2 can report a different
    // devicePixelRatio than the window scale factor, which made the CSS viewport narrower than
    // the 412 CSS px bounds and clipped the card shadow on the left.
    let Some(overlay) = app.get_webview(DOWNLOADS_WEBVIEW) else {
        return;
    };
    let content = f64::from_bits(OVERLAY_HEIGHT_BITS.load(Ordering::SeqCst));
    if content <= 0.0 {
        let _ = overlay.hide();
        return;
    }
    let dpr = {
        let stored = f64::from_bits(OVERLAY_DPR_BITS.load(Ordering::SeqCst));
        if stored > 0.5 {
            stored
        } else {
            scale
        }
    };
    let bar_px = (TOP_BAR_HEIGHT as f64 * scale).round() as i32;
    let max_height = (inner.height as i32 - bar_px).max(0);
    let width_px = (OVERLAY_WIDTH * dpr).round().max(1.0) as u32;
    let height_px = ((OVERLAY_TOP_PAD + content + OVERLAY_BOTTOM_PAD) * dpr)
        .round()
        .max(1.0) as u32;
    let height_px = height_px.min(max_height as u32);
    if height_px == 0 || inner.width == 0 {
        let _ = overlay.hide();
        return;
    }
    let x = (inner.width as i32 - width_px as i32).max(0);
    let _ = overlay.set_position(PhysicalPosition::new(x, bar_px));
    let _ = overlay.set_size(PhysicalSize::new(width_px.min(inner.width), height_px));
    let _ = overlay.show();
    let viewport = ((inner.height as i32 - bar_px).max(0) as f64 / dpr).max(0.0);
    let script =
        format!("window.__dscDownloadsViewport && window.__dscDownloadsViewport({viewport});");
    eval_overlay(app, script);
}

/// Forward site light/dark changes; overlay colors stay built-in so a site cannot hide cards.
pub fn sync_overlay_theme(app: &AppHandle, dark: bool) {
    let script = format!(
        "window.__dscDownloadsTheme && window.__dscDownloadsTheme({});",
        serde_json::json!(dark)
    );
    eval_overlay(app, script);
}

/// Re-render existing download cards and tooltips in the newly selected language.
pub fn sync_overlay_language(app: &AppHandle, language: Language) {
    eval_overlay(app, overlay_language_script(language));
}

fn overlay_language_script(language: Language) -> String {
    let copy = serde_json::json!(i18n::download_copy(language));
    format!("window.__dscDownloadsCopy && window.__dscDownloadsCopy({copy});")
}

#[cfg(target_os = "windows")]
fn start_watch(app: AppHandle, id: u64, path: PathBuf) {
    std::thread::spawn(move || watch_download(app, id, path));
}

#[cfg(not(target_os = "windows"))]
fn start_watch(_app: AppHandle, _id: u64, _path: PathBuf) {}

#[cfg(any(target_os = "windows", test))]
#[derive(Default)]
struct WatchState {
    last_size: Option<u64>,
    stable_polls: u8,
    saw_partial: bool,
}

#[cfg(any(target_os = "windows", test))]
#[derive(Clone, Copy, Debug, PartialEq)]
enum WatchStatus {
    Pending,
    Done,
    Failed,
}

/// Decide one poll of a download target: a settled final file is done, a vanished partial file
/// without a final file failed, and anything else is still pending.
#[cfg(any(target_os = "windows", test))]
fn watch_status(path: &Path, partial: &Path, state: &mut WatchState) -> WatchStatus {
    let partial_exists = partial.exists();
    if partial_exists {
        state.saw_partial = true;
    }
    match fs::metadata(path) {
        Ok(meta) if meta.is_file() => {
            if state.last_size == Some(meta.len()) && !partial_exists {
                state.stable_polls += 1;
            } else {
                state.stable_polls = 0;
            }
            state.last_size = Some(meta.len());
            if state.stable_polls >= WATCH_STABLE_POLLS {
                WatchStatus::Done
            } else {
                WatchStatus::Pending
            }
        }
        _ => {
            state.last_size = None;
            state.stable_polls = 0;
            if state.saw_partial && !partial_exists {
                WatchStatus::Failed
            } else {
                WatchStatus::Pending
            }
        }
    }
}

/// A download that never produces a final or partial file must not occupy the tracker forever.
#[cfg(any(target_os = "windows", test))]
fn watch_start_timed_out(state: &WatchState, elapsed: std::time::Duration) -> bool {
    !state.saw_partial && elapsed >= WATCH_START_TIMEOUT
}

#[cfg(any(target_os = "windows", test))]
fn watch_stall_timed_out(elapsed: std::time::Duration) -> bool {
    elapsed >= WATCH_STALL_TIMEOUT
}

/// WebView2 can finish a download without firing `StateChanged`/`Finished`, so watch for the
/// final file to settle on disk and complete the tracked download as a fallback.
#[cfg(target_os = "windows")]
fn watch_download(app: AppHandle, id: u64, path: PathBuf) {
    let partial = partial_path(&path);
    let mut state = WatchState::default();
    let mut settled_since: Option<std::time::Instant> = None;
    let started = std::time::Instant::now();
    let mut last_progress = started;
    let mut last_partial_len = None;
    let mut last_final_len = None;
    loop {
        let still_pending = tracker().contains(id);
        if !still_pending {
            return;
        }
        let partial_len = fs::metadata(&partial)
            .ok()
            .filter(|meta| meta.is_file())
            .map(|meta| meta.len());
        let final_len = fs::metadata(&path)
            .ok()
            .filter(|meta| meta.is_file())
            .map(|meta| meta.len());
        if partial_len != last_partial_len || final_len != last_final_len {
            last_progress = std::time::Instant::now();
            last_partial_len = partial_len;
            last_final_len = final_len;
        }
        match watch_status(&path, &partial, &mut state) {
            WatchStatus::Pending => {
                settled_since = None;
                if watch_start_timed_out(&state, started.elapsed())
                    || watch_stall_timed_out(last_progress.elapsed())
                {
                    finish_watched(&app, id, WatchStatus::Failed);
                    return;
                }
            }
            status @ (WatchStatus::Done | WatchStatus::Failed) => {
                let since = *settled_since.get_or_insert_with(std::time::Instant::now);
                if since.elapsed() >= WATCH_FINISHED_GRACE {
                    finish_watched(&app, id, status);
                    return;
                }
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
}

#[cfg(target_os = "windows")]
fn finish_watched(app: &AppHandle, id: u64, status: WatchStatus) {
    let claimed = {
        let mut ledger = tracker();
        ledger.settle_by_id(id, status == WatchStatus::Failed)
    };
    let Some(entry) = claimed else {
        return;
    };
    let language = app.state::<AppState>().snapshot().language;
    match status {
        WatchStatus::Done => {
            announce_done(app, language, entry.id, Some(&entry.path));
            crate::diag::info(format!("downloaded: {}", entry.path.display()));
        }
        WatchStatus::Failed => {
            let name = entry
                .path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            announce_failed(app, language, entry.id, &name, &entry.url);
        }
        WatchStatus::Pending => {}
    }
}

fn partial_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(".crdownload");
    PathBuf::from(name)
}

fn occupied(path: &Path) -> bool {
    path.exists() || partial_path(path).exists()
}

/// Directory chosen in settings, if it is still usable; otherwise `None`
/// leaves WebView2's default destination untouched.
pub fn configured_dir(app: &AppHandle) -> Option<PathBuf> {
    let raw = app.state::<AppState>().snapshot().download_dir?;
    let dir = PathBuf::from(raw);
    if !dir.is_absolute() {
        return None;
    }
    if fs::create_dir_all(&dir).is_ok() && dir.is_dir() {
        Some(dir)
    } else {
        None
    }
}

/// Accept an absolute directory path, create it, and confirm it is writable.
pub fn validate_dir(raw: &str) -> Result<PathBuf, ()> {
    let cleaned = raw.trim().trim_matches('"').trim();
    let dir = PathBuf::from(cleaned);
    if cleaned.is_empty() || !dir.is_absolute() {
        return Err(());
    }
    fs::create_dir_all(&dir).map_err(|_| ())?;
    if !dir.is_dir() {
        return Err(());
    }
    let probe = dir.join(format!(".dsc-write-probe-{}", std::process::id()));
    fs::write(&probe, []).map_err(|_| ())?;
    let _ = fs::remove_file(&probe);
    Ok(dir)
}

/// Avoid overwriting an existing file; WebView default naming differs across platforms.
pub fn unique_path(dir: &Path, file_name: &OsStr) -> PathBuf {
    let first = dir.join(file_name);
    if !occupied(&first) {
        return first;
    }
    let name = Path::new(file_name);
    let stem = name
        .file_stem()
        .unwrap_or(name.as_os_str())
        .to_string_lossy();
    let extension = name.extension().map(|ext| ext.to_string_lossy());
    for index in 1..10_000u32 {
        let candidate = match &extension {
            Some(ext) => dir.join(format!("{stem} ({index}).{ext}")),
            None => dir.join(format!("{stem} ({index})")),
        };
        if !occupied(&candidate) {
            return candidate;
        }
    }
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0);
    match &extension {
        Some(ext) => dir.join(format!("{stem} ({stamp}).{ext}")),
        None => dir.join(format!("{stem} ({stamp})")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(label: &str) -> PathBuf {
        let mut dir = std::env::temp_dir();
        dir.push(format!(
            "dsc-{label}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    #[test]
    fn validates_absolute_writable_dirs() {
        let dir = temp_dir("validate");
        let raw = format!(" \"{}\" ", dir.display());
        assert!(validate_dir(&raw).is_ok());
        assert!(validate_dir("relative\\path").is_err());
        assert!(validate_dir("").is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn names_duplicate_downloads() {
        let dir = temp_dir("unique");
        fs::write(dir.join("report.pdf"), b"x").expect("seed file");
        assert_eq!(
            unique_path(&dir, OsStr::new("report.pdf")),
            dir.join("report (1).pdf")
        );
        fs::write(dir.join("report (1).pdf"), b"x").expect("seed duplicate");
        assert_eq!(
            unique_path(&dir, OsStr::new("report.pdf")),
            dir.join("report (2).pdf")
        );
        assert_eq!(unique_path(&dir, OsStr::new("notes")), dir.join("notes"));
        fs::write(dir.join("notes"), b"x").expect("seed extensionless");
        assert_eq!(
            unique_path(&dir, OsStr::new("notes")),
            dir.join("notes (1)")
        );
        fs::write(dir.join("notes (1).crdownload"), b"x").expect("seed partial");
        assert_eq!(
            unique_path(&dir, OsStr::new("notes")),
            dir.join("notes (2)")
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn queues_destinations_per_url_in_request_order() {
        let mut tracker = DownloadTracker::default();
        let first = tracker.begin("https://example.com/a", Path::new("a (1).bin"));
        let _ = tracker.begin("https://example.com/b", Path::new("b.bin"));
        let second = tracker.begin("https://example.com/a", Path::new("a (2).bin"));

        let entry = tracker
            .take_by_url("https://example.com/a")
            .expect("first a");
        assert_eq!(entry.id, first);
        assert_eq!(entry.path, PathBuf::from("a (1).bin"));
        let entry = tracker.take_by_url("https://example.com/b").expect("b");
        assert_eq!(entry.path, PathBuf::from("b.bin"));
        let entry = tracker
            .take_by_url("https://example.com/a")
            .expect("second a");
        assert_eq!(entry.id, second);
        assert_eq!(entry.path, PathBuf::from("a (2).bin"));
        assert!(tracker.take_by_url("https://example.com/a").is_none());
    }

    #[test]
    fn caps_pending_downloads() {
        let mut tracker = DownloadTracker::default();
        for index in 0..=MAX_PENDING_DOWNLOADS {
            tracker.begin(
                &format!("https://example.com/{index}"),
                Path::new(&format!("{index}.bin")),
            );
        }
        assert_eq!(tracker.pending.len(), MAX_PENDING_DOWNLOADS);
        assert!(tracker.take_by_url("https://example.com/0").is_none());
        assert!(tracker.take_by_url("https://example.com/1").is_some());
    }

    #[test]
    fn takes_pending_download_by_id_once() {
        let mut tracker = DownloadTracker::default();
        let id = tracker.begin("https://example.com/a", Path::new("a.bin"));
        assert!(tracker.contains(id));
        let entry = tracker.take_by_id(id).expect("watcher completion");
        assert_eq!(entry.url, "https://example.com/a");
        assert!(!tracker.contains(id));
        assert!(tracker.take_by_id(id).is_none());
        assert!(tracker.take_by_url("https://example.com/a").is_none());
        assert!(tracker.pending.is_empty());
    }

    #[test]
    fn watcher_completion_absorbs_late_finished_for_same_url() {
        let mut tracker = DownloadTracker::default();
        let first = tracker.begin("https://example.com/a", Path::new("a.bin"));
        let second = tracker.begin("https://example.com/a", Path::new("a (1).bin"));
        let claimed = tracker
            .settle_by_id(first, false)
            .expect("watcher claims first");
        assert_eq!(claimed.id, first);
        assert!(matches!(
            tracker.claim_finished("https://example.com/a", Some(Path::new("a.bin")), true),
            FinishedClaim::Duplicate
        ));
        match tracker.claim_finished("https://example.com/a", Some(Path::new("a (1).bin")), true) {
            FinishedClaim::Entry(entry) => {
                assert_eq!(entry.id, second);
                assert_eq!(entry.path, PathBuf::from("a (1).bin"));
            }
            _ => panic!("second download should remain claimable"),
        }
        assert!(matches!(
            tracker.claim_finished("https://example.com/a", None, true),
            FinishedClaim::Unknown
        ));
        assert!(tracker.pending.is_empty());
    }

    #[test]
    fn finished_before_watcher_claims_entry_once() {
        let mut tracker = DownloadTracker::default();
        let id = tracker.begin("https://example.com/a", Path::new("a.bin"));
        match tracker.claim_finished("https://example.com/a", None, true) {
            FinishedClaim::Entry(entry) => assert_eq!(entry.id, id),
            _ => panic!("finished should claim the pending download"),
        }
        assert!(tracker.settle_by_id(id, false).is_none());
        assert!(matches!(
            tracker.claim_finished("https://example.com/a", None, true),
            FinishedClaim::Unknown
        ));
    }

    #[test]
    fn watcher_recognizes_settled_file_and_failed_partial() {
        let dir = temp_dir("watch");
        let path = dir.join("file.bin");
        let partial = dir.join("file.bin.crdownload");
        let mut state = WatchState::default();
        assert_eq!(
            watch_status(&path, &partial, &mut state),
            WatchStatus::Pending
        );

        fs::write(&partial, b"x").expect("seed partial");
        assert_eq!(
            watch_status(&path, &partial, &mut state),
            WatchStatus::Pending
        );
        fs::remove_file(&partial).expect("remove partial");
        assert_eq!(
            watch_status(&path, &partial, &mut state),
            WatchStatus::Failed
        );

        let mut state = WatchState::default();
        fs::write(&path, b"data").expect("seed final");
        for _ in 0..WATCH_STABLE_POLLS {
            assert_eq!(
                watch_status(&path, &partial, &mut state),
                WatchStatus::Pending
            );
        }
        assert_eq!(watch_status(&path, &partial, &mut state), WatchStatus::Done);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn watcher_times_out_when_neither_final_nor_partial_appears() {
        let state = WatchState::default();
        assert!(!watch_start_timed_out(
            &state,
            WATCH_START_TIMEOUT - std::time::Duration::from_secs(1)
        ));
        assert!(watch_start_timed_out(
            &state,
            WATCH_START_TIMEOUT + std::time::Duration::from_secs(1)
        ));
        let partial_seen = WatchState {
            saw_partial: true,
            ..WatchState::default()
        };
        assert!(!watch_start_timed_out(
            &partial_seen,
            WATCH_START_TIMEOUT + std::time::Duration::from_secs(1)
        ));
        assert!(watch_stall_timed_out(
            WATCH_STALL_TIMEOUT + std::time::Duration::from_secs(1)
        ));
        assert!(!watch_stall_timed_out(
            WATCH_STALL_TIMEOUT - std::time::Duration::from_secs(1)
        ));
    }

    #[test]
    fn completed_downloads_issue_single_use_action_tokens() {
        let mut tracker = DownloadTracker::default();
        let open = tracker.record_completed(Path::new("C:\\dir\\a.pdf"));
        assert!(valid_token(&open));
        assert_eq!(
            tracker.take_completed(&open),
            Some(PathBuf::from("C:\\dir\\a.pdf"))
        );
        assert_eq!(tracker.take_completed(&open), None);
    }

    #[test]
    fn completed_downloads_are_capped() {
        let mut tracker = DownloadTracker::default();
        let mut first_token = String::new();
        for index in 0..=MAX_COMPLETED_DOWNLOADS {
            let open = tracker.record_completed(Path::new(&format!("{index}.bin")));
            if index == 0 {
                first_token = open;
            }
        }
        assert_eq!(tracker.completed.len(), MAX_COMPLETED_DOWNLOADS);
        assert_eq!(tracker.take_completed(&first_token), None);
    }

    #[test]
    fn validates_action_tokens() {
        assert!(valid_token("abc123"));
        assert!(!valid_token(""));
        assert!(!valid_token("not-hex"));
        assert!(!valid_token(&"a".repeat(65)));

        let url =
            Url::parse("https://chat.deepseek.com/__dsc_action__/open-download?token=abcd&t=1")
                .unwrap();
        assert_eq!(action_token(&url).as_deref(), Some("abcd"));
        let duplicated = Url::parse(
            "https://chat.deepseek.com/__dsc_action__/open-download?token=abcd&token=ef01",
        )
        .unwrap();
        assert!(action_token(&duplicated).is_none());
    }

    #[test]
    fn finished_matches_pending_by_path_when_same_url_completes_out_of_order() {
        let mut tracker = DownloadTracker::default();
        let first = tracker.begin("https://example.com/a", Path::new("a.bin"));
        let second = tracker.begin("https://example.com/a", Path::new("a (1).bin"));
        match tracker.claim_finished("https://example.com/a", Some(Path::new("a (1).bin")), true) {
            FinishedClaim::Entry(entry) => assert_eq!(entry.id, second),
            _ => panic!("second download should be claimed by its path"),
        }
        match tracker.claim_finished("https://example.com/a", Some(Path::new("a.bin")), true) {
            FinishedClaim::Entry(entry) => assert_eq!(entry.id, first),
            _ => panic!("first download should remain claimable"),
        }
        assert!(tracker.pending.is_empty());
    }

    #[test]
    fn watcher_tombstone_does_not_swallow_another_path() {
        let mut tracker = DownloadTracker::default();
        let first = tracker.begin("https://example.com/a", Path::new("a.bin"));
        let second = tracker.begin("https://example.com/a", Path::new("a (1).bin"));
        assert_eq!(
            tracker
                .settle_by_id(first, false)
                .expect("watcher claims first")
                .id,
            first
        );
        match tracker.claim_finished("https://example.com/a", Some(Path::new("a (1).bin")), true) {
            FinishedClaim::Entry(entry) => assert_eq!(entry.id, second),
            _ => panic!("second download should remain claimable"),
        }
        assert!(matches!(
            tracker.claim_finished("https://example.com/a", Some(Path::new("a.bin")), true),
            FinishedClaim::Duplicate
        ));
        assert!(tracker.pending.is_empty());
    }

    #[test]
    fn stale_tombstone_expires_before_next_download() {
        let mut tracker = DownloadTracker::default();
        let first = tracker.begin("https://example.com/a", Path::new("a.bin"));
        assert!(tracker.settle_by_id(first, false).is_some());
        tracker.settled[0].settled_at =
            std::time::Instant::now() - SETTLED_TTL - std::time::Duration::from_secs(1);
        let second = tracker.begin("https://example.com/a", Path::new("a (1).bin"));
        match tracker.claim_finished("https://example.com/a", None, true) {
            FinishedClaim::Entry(entry) => assert_eq!(entry.id, second),
            _ => panic!("expired tombstone must not swallow a newer download"),
        }
    }

    #[test]
    fn late_success_after_watcher_failure_reclaims_the_failed_download() {
        let mut tracker = DownloadTracker::default();
        let first = tracker.begin("https://example.com/a", Path::new("a.bin"));
        assert_eq!(
            tracker
                .settle_by_id(first, true)
                .expect("watcher marks failed")
                .id,
            first
        );
        match tracker.claim_finished("https://example.com/a", Some(Path::new("a.bin")), true) {
            FinishedClaim::Entry(entry) => assert_eq!(entry.id, first),
            _ => panic!("late successful Finished should correct the failed card"),
        }
        assert!(tracker.pending.is_empty());
        assert!(tracker.settled.is_empty());
    }

    #[test]
    fn language_switch_pushes_the_overlay_copy_pack() {
        let script = overlay_language_script(Language::En);
        assert!(script.contains("window.__dscDownloadsCopy"));
        assert!(script.contains("\"lang\":\"en\""));
        assert!(script.contains("\"openTitle\":\"Downloaded: Open file: {name}\""));
    }

    #[test]
    fn display_folder_keeps_the_directory_tail() {
        let path = Path::new("alpha")
            .join("beta")
            .join("gamma")
            .join("delta")
            .join("file.bin");
        let (name, folder) = file_parts(&path);
        assert_eq!(name, "file.bin");
        let tail = Path::new("beta").join("gamma").join("delta");
        assert_eq!(
            folder,
            format!("…{}{}", std::path::MAIN_SEPARATOR, tail.display())
        );
        let short = Path::new("dir").join("a.py");
        assert_eq!(file_parts(&short).1, Path::new("dir").display().to_string());
        #[cfg(target_os = "windows")]
        {
            assert_eq!(
                display_folder(Path::new("C:\\work\\docs\\file.bin")),
                "C:\\work\\docs"
            );
            assert_eq!(
                display_folder(Path::new("C:\\a\\b\\c\\file.bin")),
                "…\\a\\b\\c"
            );
            assert_eq!(
                display_folder(Path::new("\\\\server\\share\\a\\b\\c\\file.bin")),
                "…\\a\\b\\c"
            );
        }
    }
}
