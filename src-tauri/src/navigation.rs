use std::net::IpAddr;

use tauri::{AppHandle, Manager};
use url::Url;

use crate::constants::{action, ACTION_PREFIX};
use crate::settings::{default_url, validate_url, AppState};
use crate::settings_window;
use crate::window;

/// Main-frame navigation guard. Sentinel actions never reach the network.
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

pub fn open_in_system_browser(url: &Url) -> bool {
    if matches!(url.scheme(), "http" | "https" | "mailto" | "tel") {
        let _ = open::that_detached(url.as_str());
        true
    } else {
        false
    }
}

fn dispatch(app: &AppHandle, name: &str, url: &Url) {
    match name {
        action::OPEN_SETTINGS => settings_window::open(app),
        action::OPEN_EXTERNAL => open_external_query(url),
        action::DRAG => window::start_drag(app),
        action::MINIMIZE => window::minimize(app),
        action::MAXIMIZE => window::toggle_maximize(app),
        action::CLOSE => window::hide(app),
        action::TOGGLE_PIN => window::toggle_pin(app),
        action::THEME => {
            let dark = url
                .query_pairs()
                .any(|(key, value)| key == "mode" && value == "dark");
            window::apply_theme(app, dark);
        }
        _ => {}
    }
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
}
