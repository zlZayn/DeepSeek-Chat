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
pub const TRAY_ID: &str = "tray";

pub const TOP_BAR_HEIGHT: u32 = 38;
pub const DEFAULT_WIDTH: f64 = 1100.0;
pub const DEFAULT_HEIGHT: f64 = 878.0;
pub const MIN_WIDTH: u32 = 480;
pub const MIN_HEIGHT: u32 = 420;
pub const SETTINGS_WIDTH: f64 = 480.0;
pub const SETTINGS_HEIGHT: f64 = 590.0;

pub const ACTION_PREFIX: &str = "/__dsc_action__/";

pub mod action {
    pub const OPEN_SETTINGS: &str = "open-settings";
    pub const OPEN_EXTERNAL: &str = "open-external";
    pub const DRAG: &str = "drag";
    pub const MINIMIZE: &str = "minimize";
    pub const MAXIMIZE: &str = "maximize";
    pub const CLOSE: &str = "close";
    pub const TOGGLE_PIN: &str = "toggle-pin";
    pub const THEME: &str = "theme";
    pub const SHELL_READY: &str = "shell-ready";
}
