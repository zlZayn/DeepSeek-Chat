use std::net::IpAddr;

use serde_json::Value;
use tauri::{AppHandle, Manager};
use url::Url;

use crate::constants::{action, ACTION_PREFIX};
use crate::settings::{default_url, validate_url, AppState};
use crate::settings_window;
use crate::window::{self, ThemeTokens};

/// Site webview navigation guard. Sentinel actions never reach the network.
pub fn handle(app: &AppHandle, url: &Url) -> bool {
    if let Some(name) = url.path().strip_prefix(ACTION_PREFIX) {
        dispatch(app, name, url);
        return false;
    }

    match url.scheme() {
        "http" | "https" => {
            let host = url.host_str().unwrap_or_default();
            if host_allowed(host, &base_host(app)) {
                true
            } else {
                open_in_system_browser(url);
                false
            }
        }
        "about" | "blob" | "data" => true,
        "mailto" | "tel" => {
            open_in_system_browser(url);
            false
        }
        _ => false,
    }
}

/// The local title bar accepts sentinel actions and local pages only.
pub fn handle_chrome(app: &AppHandle, url: &Url) -> bool {
    if let Some(name) = url.path().strip_prefix(ACTION_PREFIX) {
        dispatch(app, name, url);
        return false;
    }
    match url.scheme() {
        "tauri" | "about" => true,
        "http" | "https" => matches!(
            url.host_str(),
            Some("tauri.localhost") | Some("localhost") | Some("127.0.0.1")
        ),
        _ => false,
    }
}

pub fn open_in_system_browser(url: &Url) {
    if matches!(url.scheme(), "http" | "https" | "mailto" | "tel") {
        let _ = open::that_detached(url.as_str());
    }
}

fn dispatch(app: &AppHandle, name: &str, url: &Url) {
    match name {
        action::OPEN_SETTINGS => settings_window::toggle_from_gear(app),
        action::OPEN_EXTERNAL => open_external_query(url),
        action::DRAG => window::start_drag(app),
        action::MINIMIZE => window::minimize(app),
        action::MAXIMIZE => window::toggle_maximize(app),
        action::CLOSE => window::hide(app),
        action::TOGGLE_PIN => window::toggle_pin(app),
        action::SHELL_READY => window::sync_shell_state(app),
        action::ACTIVITY => window::set_site_busy(parse_busy(url)),
        action::THEME => {
            let (dark, tokens) = parse_theme(url);
            window::apply_theme(app, dark, tokens);
        }
        _ => {}
    }
}

fn parse_theme(url: &Url) -> (bool, ThemeTokens) {
    let mut dark = false;
    let mut map = serde_json::Map::new();
    for (key, value) in url.query_pairs() {
        match key.as_ref() {
            "mode" => dark = value == "dark",
            "bg" | "fg" | "icon" | "border" | "hover" | "accent" | "brand" => {
                map.insert(key.into_owned(), Value::String(value.into_owned()));
            }
            _ => {}
        }
    }
    let tokens = serde_json::from_value(Value::Object(map)).unwrap_or_default();
    (dark, tokens)
}

fn parse_busy(url: &Url) -> bool {
    url.query_pairs()
        .any(|(key, value)| key == "busy" && value == "1")
}

fn open_external_query(url: &Url) {
    if let Some((_, target)) = url.query_pairs().find(|(key, _)| key == "url") {
        if let Ok(parsed) = Url::parse(target.as_ref()) {
            open_in_system_browser(&parsed);
        }
    }
}

fn base_host(app: &AppHandle) -> String {
    let configured = app.state::<AppState>().snapshot().url;
    validate_url(&configured)
        .ok()
        .and_then(|url| url.host_str().map(str::to_owned))
        .unwrap_or_else(|| {
            default_url()
                .host_str()
                .map(str::to_owned)
                .unwrap_or_default()
        })
}

fn registrable_root(host: &str) -> String {
    let host = host.trim_start_matches("www.").to_lowercase();
    if host.parse::<IpAddr>().is_ok() {
        return host;
    }
    let parts: Vec<&str> = host.split('.').filter(|part| !part.is_empty()).collect();
    if parts.len() > 2 {
        parts[parts.len() - 2..].join(".")
    } else {
        host
    }
}

fn host_allowed(host: &str, base_host: &str) -> bool {
    if host.is_empty() || base_host.is_empty() {
        return false;
    }
    let host = host.to_lowercase();
    let base = base_host.to_lowercase();
    if base.parse::<IpAddr>().is_ok() {
        return host == base;
    }
    let root = registrable_root(&base);
    !root.is_empty() && (host == root || host.ends_with(&format!(".{root}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deepseek_subdomains_stay_in_app() {
        assert!(host_allowed("chat.deepseek.com", "chat.deepseek.com"));
        assert!(host_allowed("account.deepseek.com", "chat.deepseek.com"));
        assert!(host_allowed("deepseek.com", "chat.deepseek.com"));
        assert!(!host_allowed("evil-deepseek.com", "chat.deepseek.com"));
        assert!(!host_allowed("github.com", "chat.deepseek.com"));
    }

    #[test]
    fn ip_hosts_match_exactly() {
        assert!(host_allowed("127.0.0.1", "127.0.0.1"));
        assert!(!host_allowed("127.0.0.2", "127.0.0.1"));
    }

    #[test]
    fn parses_theme_tokens() {
        let url = Url::parse(
            "http://tauri.localhost/__dsc_action__/theme?mode=dark&bg=%23151517&fg=%23f9fafb&accent=%235686fe",
        )
        .unwrap();
        let (dark, tokens) = parse_theme(&url);
        assert!(dark);
        assert_eq!(tokens.bg.as_deref(), Some("#151517"));
        assert_eq!(tokens.fg.as_deref(), Some("#f9fafb"));
        assert_eq!(tokens.accent.as_deref(), Some("#5686fe"));
        assert!(tokens.brand.is_none());
    }

    #[test]
    fn parses_all_theme_tokens() {
        let url = Url::parse(
            "http://tauri.localhost/__dsc_action__/theme?mode=dark&bg=%231&fg=%232&icon=%233&border=%234&hover=%235&accent=%236&brand=%237",
        )
        .unwrap();
        let (dark, tokens) = parse_theme(&url);
        assert!(dark);
        assert_eq!(tokens.bg.as_deref(), Some("#1"));
        assert_eq!(tokens.fg.as_deref(), Some("#2"));
        assert_eq!(tokens.icon.as_deref(), Some("#3"));
        assert_eq!(tokens.border.as_deref(), Some("#4"));
        assert_eq!(tokens.hover.as_deref(), Some("#5"));
        assert_eq!(tokens.accent.as_deref(), Some("#6"));
        assert_eq!(tokens.brand.as_deref(), Some("#7"));
    }

    #[test]
    fn parses_site_activity() {
        let busy = Url::parse("http://tauri.localhost/__dsc_action__/activity?busy=1").unwrap();
        let idle = Url::parse("http://tauri.localhost/__dsc_action__/activity?busy=0").unwrap();
        assert!(parse_busy(&busy));
        assert!(!parse_busy(&idle));
    }
}
