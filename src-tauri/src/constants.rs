pub const APP_NAME: &str = "DeepSeek Chat";
pub const DEFAULT_URL: &str = "https://chat.deepseek.com";
pub const SETTINGS_FILE: &str = "settings.json";
pub const AUTOSTART_ARG: &str = "--autostart";

pub const MAIN_WINDOW: &str = "main";
pub const SETTINGS_WINDOW: &str = "settings";
pub const SETTINGS_PAGE: &str = "settings/index.html";
pub const SITE_WEBVIEW: &str = "site";
pub const TITLEBAR_WEBVIEW: &str = "titlebar";
pub const TITLEBAR_PAGE: &str = "titlebar/index.html";
pub const DOWNLOADS_WEBVIEW: &str = "downloads";
pub const DOWNLOADS_PAGE: &str = "downloads/index.html";
pub const TRAY_ID: &str = "tray";

pub const TOP_BAR_HEIGHT: u32 = 38;
pub const DEFAULT_WIDTH: f64 = 1100.0;
pub const DEFAULT_HEIGHT: f64 = 878.0;
pub const MIN_WIDTH: u32 = 480;
pub const MIN_HEIGHT: u32 = 420;
pub const SETTINGS_WIDTH: f64 = 480.0;
pub const SETTINGS_HEIGHT: f64 = 590.0;

pub const ACTION_PREFIX: &str = "/__dsc_action__/";
pub const ZOOM_SIGNAL_PREFIX: &str = "__dsc_zoom__:";

#[cfg(target_os = "macos")]
pub const MAC_MENU_SETTINGS: &str = "mac-open-settings";
#[cfg(target_os = "macos")]
pub const MAC_MENU_HIDE: &str = "mac-hide-window";
#[cfg(target_os = "macos")]
pub const MAC_MENU_MINIMIZE: &str = "mac-minimize-window";

pub mod action {
    pub const OPEN_SETTINGS: &str = "open-settings";
    pub const OPEN_EXTERNAL: &str = "open-external";
    pub const OPEN_DOWNLOAD: &str = "open-download";
    pub const OPEN_DOWNLOAD_FOLDER: &str = "open-download-folder";
    pub const DRAG: &str = "drag";
    pub const MINIMIZE: &str = "minimize";
    pub const MAXIMIZE: &str = "maximize";
    pub const CLOSE: &str = "close";
    pub const TOGGLE_PIN: &str = "toggle-pin";
    pub const THEME: &str = "theme";
    pub const ACTIVITY: &str = "activity";
    pub const SHELL_READY: &str = "shell-ready";
    pub const ZOOM_IN: &str = "zoom-in";
    pub const ZOOM_OUT: &str = "zoom-out";
    pub const ZOOM_RESET: &str = "zoom-reset";
}
