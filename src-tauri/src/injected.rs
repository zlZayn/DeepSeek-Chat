use serde_json::{json, Value};

use crate::constants::{self, action, APP_NAME, ACTION_PREFIX};
use crate::i18n;
use crate::settings::Language;

/// Initialization script shared by every page loaded in the main webview.
/// The boot object is the single contract between Rust and the injected shell.
pub fn initialization_script(pinned: bool, maximized: bool, language: Language) -> String {
    let boot = json!({
        "barHeight": constants::TOP_BAR_HEIGHT,
        "title": APP_NAME,
        "actionBase": ACTION_PREFIX,
        "actions": {
            "openSettings": action::OPEN_SETTINGS,
            "openExternal": action::OPEN_EXTERNAL,
            "drag": action::DRAG,
            "minimize": action::MINIMIZE,
            "maximize": action::MAXIMIZE,
            "close": action::CLOSE,
            "togglePin": action::TOGGLE_PIN,
        },
        "logoPath": logo_path(),
        "labels": i18n::labels(language),
        "state": shell_state(pinned, maximized),
    });
    format!(
        "window.__dscBoot = {boot};\n{}\n{}\n{}",
        include_str!("../../src/inject/icons.js"),
        include_str!("../../src/inject/shell.js"),
        include_str!("../../src/inject/links.js")
    )
}

pub fn update_script(pinned: bool, maximized: bool, language: Language) -> String {
    let mut update = shell_state(pinned, maximized);
    update["labels"] = json!(i18n::labels(language));
    format!("window.__dscShell && window.__dscShell.update({update});")
}

fn shell_state(pinned: bool, maximized: bool) -> Value {
    json!({
        "pinned": pinned,
        "maximized": maximized,
    })
}

fn logo_path() -> &'static str {
    const SVG: &str = include_str!("../../src/assets/logo.svg");
    const START: &str = "d=\"";
    SVG.find(START)
        .and_then(|offset| {
            let rest = &SVG[offset + START.len()..];
            rest.find('"').map(|end| &rest[..end])
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logo_path_is_extracted() {
        let path = logo_path();
        assert!(path.starts_with('M'));
        assert!(path.len() > 100);
    }

    #[test]
    fn script_contains_boot_contract() {
        let script = initialization_script(true, false, Language::En);
        assert!(script.contains("window.__dscBoot"));
        assert!(script.contains("window.__dscIcons"));
        assert!(script.contains("\"pinned\":true"));
        assert!(script.contains("\"pinOff\":\"Pin on top\""));
    }
}
