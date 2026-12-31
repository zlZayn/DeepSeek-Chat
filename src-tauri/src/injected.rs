use serde_json::{json, Value};

use crate::constants::{action, ACTION_PREFIX, APP_NAME, ZOOM_SIGNAL_PREFIX};
use crate::i18n;
use crate::language::Language;
use crate::window::ThemeTokens;

/// Scripts injected into the site webview: sentinel protocol, focus, downloads, zoom signal, theme and activity.
pub fn site_script() -> String {
    let boot = json!({
        "platform": std::env::consts::OS,
        "actionBase": ACTION_PREFIX,
        "zoomSignal": ZOOM_SIGNAL_PREFIX,
        "actions": {
            "openExternal": action::OPEN_EXTERNAL,
            "theme": action::THEME,
            "zoomIn": action::ZOOM_IN,
            "zoomOut": action::ZOOM_OUT,
            "zoomReset": action::ZOOM_RESET,
            "activity": action::ACTIVITY,
        },
    });
    format!(
        "window.__dscBoot = {boot};\n{}\n{}\n{}\n{}\n{}\n{}",
        include_str!("../../src/inject/links.js"),
        include_str!("../../src/inject/focus.js"),
        include_str!("../../src/inject/download.js"),
        include_str!("../../src/inject/zoom.js"),
        include_str!("../../src/inject/theme.js"),
        include_str!("../../src/inject/activity.js"),
    )
}

/// Boot script for the local titlebar webview, run before its page scripts.
pub fn titlebar_boot(
    pinned: bool,
    maximized: bool,
    language: Language,
    dark: Option<bool>,
    tokens: &ThemeTokens,
) -> String {
    let boot = json!({
        "title": APP_NAME,
        "lang": language.html_lang(),
        "platform": std::env::consts::OS,
        "actionBase": ACTION_PREFIX,
        "actions": {
            "openSettings": action::OPEN_SETTINGS,
            "drag": action::DRAG,
            "minimize": action::MINIMIZE,
            "maximize": action::MAXIMIZE,
            "close": action::CLOSE,
            "togglePin": action::TOGGLE_PIN,
            "ready": action::SHELL_READY,
        },
        "logoPath": logo_path_data(),
        "labels": i18n::labels(language),
        "state": shell_state(pinned, maximized, dark, tokens),
    });
    format!("window.__dscBoot = {boot};")
}

/// Re-focus the chat composer after the window is summoned, retrying briefly until it exists.
pub fn focus_composer_script() -> &'static str {
    "(() => { let left = 20; const tick = () => { const ready = typeof window.__dscFocusComposer === 'function' && window.__dscFocusComposer(); if (!ready && --left > 0) setTimeout(tick, 120); }; tick(); })();"
}

pub fn update_script(
    pinned: bool,
    maximized: bool,
    language: Language,
    dark: Option<bool>,
    tokens: &ThemeTokens,
) -> String {
    let mut update = shell_state(pinned, maximized, dark, tokens);
    update["labels"] = json!(i18n::labels(language));
    update["lang"] = json!(language.html_lang());
    format!("window.__dscShell && window.__dscShell.update({update});")
}

fn shell_state(pinned: bool, maximized: bool, dark: Option<bool>, tokens: &ThemeTokens) -> Value {
    json!({
        "pinned": pinned,
        "maximized": maximized,
        "dark": dark,
        "tokens": tokens,
    })
}

/// `id` attribute of the `<path>` in `assets/logo.svg` that supplies the titlebar logo.
const LOGO_PATH_ID: &str = "dsc-logo-path";

/// SVG path data (`d` attribute) for the titlebar brand mark.
fn logo_path_data() -> &'static str {
    logo_path_from(include_str!("../../src/assets/logo.svg")).unwrap_or_default()
}

/// Extract the `d` attribute of the `<path>` tagged with `LOGO_PATH_ID`, ignoring other paths.
fn logo_path_from(svg: &str) -> Option<&str> {
    svg.match_indices("<path").find_map(|(index, _)| {
        let tag = &svg[index..];
        let tag = &tag[..tag.find('>')?];
        if path_attribute(tag, "id") != Some(LOGO_PATH_ID) {
            return None;
        }
        path_attribute(tag, "d")
    })
}

/// Read an attribute value from a start tag, matching `name="` at an attribute boundary.
fn path_attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let needle = format!("{name}=\"");
    let (index, _) = tag.match_indices(&needle).find(|(index, _)| {
        tag[..*index]
            .chars()
            .next_back()
            .is_some_and(char::is_whitespace)
    })?;
    let rest = &tag[index + needle.len()..];
    rest.find('"').map(|end| &rest[..end])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attribute_values<'a>(source: &'a str, attribute: &str) -> Vec<&'a str> {
        let needle = format!("{attribute}=\"");
        source
            .split(&needle)
            .skip(1)
            .filter_map(|rest| rest.split('"').next())
            .collect()
    }

    fn literal_call_keys<'a>(source: &'a str, prefix: &str) -> Vec<&'a str> {
        source
            .match_indices(prefix)
            .filter_map(|(index, _)| {
                let rest = &source[index + prefix.len()..];
                rest.split('\'').next()
            })
            .filter(|value| !value.is_empty() && value.chars().all(|ch| ch.is_ascii_alphanumeric()))
            .collect()
    }

    fn property_names<'a>(source: &'a str, prefix: &str) -> Vec<&'a str> {
        source
            .match_indices(prefix)
            .filter_map(|(index, _)| {
                let rest = &source[index + prefix.len()..];
                let len = rest
                    .find(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_'))
                    .unwrap_or(rest.len());
                (len > 0).then_some(&rest[..len])
            })
            .collect()
    }

    #[test]
    fn logo_path_data_is_extracted() {
        let path_data = logo_path_data();
        assert!(path_data.starts_with('M'));
        assert!(path_data.len() > 100);
    }

    #[test]
    fn logo_path_matches_marked_path() {
        let svg = include_str!("../../src/assets/logo.svg");
        let mut marked = svg.split("<path").skip(1).filter(|tag| {
            tag.split('>')
                .next()
                .is_some_and(|start_tag| start_tag.contains(" id=\"dsc-logo-path\""))
        });
        let tag = marked.next().expect("marked logo path in assets/logo.svg");
        assert!(marked.next().is_none(), "duplicate dsc-logo-path marker");
        let d = tag
            .split(" d=\"")
            .nth(1)
            .and_then(|rest| rest.split('"').next())
            .expect("d attribute on marked logo path");
        assert_eq!(logo_path_data(), d);
    }

    #[test]
    fn logo_path_ignores_unmarked_paths() {
        let svg = concat!(
            "<svg>",
            "<path id=\"decoy\" d=\"M0 0\"/>",
            "<path fill=\"none\" d=\"M1 1\" id=\"dsc-logo-path\"/>",
            "</svg>",
        );
        assert_eq!(logo_path_from(svg), Some("M1 1"));

        let unmarked = "<svg><path d=\"M0 0\"/></svg>";
        assert_eq!(logo_path_from(unmarked), None);
    }

    #[test]
    fn site_script_contract() {
        let script = site_script();
        assert!(script.contains("window.__dscBoot"));
        assert!(script.contains("\"openExternal\":\"open-external\""));
        assert!(script.contains("\"theme\":\"theme\""));
        assert!(script.contains("\"zoomIn\":\"zoom-in\""));
        assert!(script.contains("\"zoomOut\":\"zoom-out\""));
        assert!(script.contains("\"zoomReset\":\"zoom-reset\""));
        assert!(script.contains("\"zoomSignal\":\"__dsc_zoom__:\""));
        assert!(script.contains("\"activity\":\"activity\""));
        assert!(script.contains("\"platform\":\""));
        assert!(script.contains("window.__dscFocusComposer"));
        assert!(script.contains("window.__dscDownloadNotice"));
        assert!(script.contains("data-ds-dark-theme"));
        assert!(!script.contains("__dscIcons"));
    }

    #[test]
    fn titlebar_boot_contract() {
        let boot = titlebar_boot(
            true,
            false,
            Language::En,
            Some(true),
            &ThemeTokens::default(),
        );
        assert!(boot.contains("window.__dscBoot"));
        assert!(boot.contains("\"pinned\":true"));
        assert!(boot.contains("\"dark\":true"));
        assert!(boot.contains("\"pinOff\":\"Always on top\""));
        assert!(boot.contains(&format!("\"logoPath\":\"{}\"", logo_path_data())));
        assert!(boot.contains("\"openSettings\":\"open-settings\""));
        assert!(boot.contains("\"ready\":\"shell-ready\""));
        assert!(boot.contains("\"lang\":\"en\""));
        assert!(boot.contains("\"platform\":\""));
        for key in ["drag", "minimize", "maximize", "close", "togglePin"] {
            assert!(boot.contains(&format!("\"{key}\":")));
        }
        for key in ["pinned", "maximized", "dark", "tokens"] {
            assert!(boot.contains(&format!("\"{key}\":")));
        }
    }

    #[test]
    fn focus_script_invokes_composer() {
        let script = focus_composer_script();
        assert!(script.contains("typeof window.__dscFocusComposer"));
        assert!(script.contains("window.__dscFocusComposer()"));
    }

    #[test]
    fn update_script_carries_lang_and_labels() {
        let script = update_script(
            true,
            false,
            Language::Zh,
            Some(false),
            &ThemeTokens::default(),
        );
        assert!(script.contains("window.__dscShell && window.__dscShell.update("));
        assert!(script.contains("\"pinned\":true"));
        assert!(script.contains("\"dark\":false"));
        assert!(script.contains("\"lang\":\"zh-CN\""));
        assert!(script.contains("\"labels\":{"));
    }

    #[test]
    fn site_scripts_consume_backend_action_and_theme_keys() {
        let links = include_str!("../../src/inject/links.js");
        let theme = include_str!("../../src/inject/theme.js");
        let zoom = include_str!("../../src/inject/zoom.js");
        let activity = include_str!("../../src/inject/activity.js");
        let download = include_str!("../../src/inject/download.js");
        let settings = include_str!("../../src/settings/settings.js");

        assert!(links.contains("actions.openExternal"));
        assert!(theme.contains("actions.theme"));
        for key in ["zoomIn", "zoomOut", "zoomReset"] {
            assert!(zoom.contains(&format!("actions.{key}")), "zoom.js: {key}");
        }
        assert!(activity.contains("actions.activity"));
        assert!(download.contains("window.__dscDownloadNotice ="));
        assert!(include_str!("downloads.rs").contains("window.__dscDownloadNotice"));
        assert!(settings.contains("window.__dscSetTheme ="));
        assert!(include_str!("settings_window.rs").contains("window.__dscSetTheme"));

        let read_tokens = theme
            .split("function readTokens(body)")
            .nth(1)
            .and_then(|rest| rest.split("function report()").next())
            .expect("readTokens block");
        assert!(read_tokens.contains("readVar(style, SITE_THEME_VARS.bg)"));
        assert!(read_tokens.lines().any(|line| line.trim() == "bg,"));
        for key in ["fg", "icon", "border", "hover", "accent", "brand"] {
            assert!(
                read_tokens.contains(&format!("{key}: readVar(style, SITE_THEME_VARS.{key})")),
                "theme.js readTokens: {key}"
            );
        }
    }

    #[test]
    fn titlebar_script_consumes_boot_actions_and_labels() {
        let titlebar = include_str!("../../src/titlebar/titlebar.js");
        let labels = serde_json::to_value(i18n::labels(Language::En)).unwrap();
        let labels = labels.as_object().unwrap();

        for call in [
            "makeButton('dsc-pin', 'pin', 'togglePin')",
            "makeButton('dsc-settings', 'settings', 'openSettings')",
            "makeButton('dsc-minimize', 'minimize', 'minimize')",
            "makeButton('dsc-maximize', 'maximize', 'maximize')",
            "makeButton('dsc-close', 'close', 'close')",
            "run('drag')",
            "run('ready')",
            "run('maximize')",
        ] {
            assert!(titlebar.contains(call), "titlebar.js action call: {call}");
        }
        let used_labels = property_names(titlebar, "LABELS.");
        assert!(!used_labels.is_empty());
        for key in used_labels {
            assert!(labels.contains_key(key), "titlebar.js label key: {key}");
        }
    }

    #[test]
    fn settings_ui_keys_exist_in_labels() {
        let html = include_str!("../../src/settings/index.html");
        let settings = include_str!("../../src/settings/settings.js");
        let labels = serde_json::to_value(i18n::labels(Language::En)).unwrap();
        let labels = labels.as_object().unwrap();

        let mut html_keys = 0;
        for attribute in ["data-i18n", "data-i18n-title"] {
            for key in attribute_values(html, attribute) {
                html_keys += 1;
                assert!(labels.contains_key(key), "settings HTML {attribute}: {key}");
            }
        }
        assert!(html_keys >= 10);

        let mut js_keys = 0;
        for prefix in [
            "labelText('",
            "errorText('",
            "showToast('",
            "setHotkeyError('",
            "setUrlError('",
            "setDownloadError('",
        ] {
            for key in literal_call_keys(settings, prefix) {
                js_keys += 1;
                assert!(labels.contains_key(key), "settings.js {prefix}: {key}");
            }
        }
        assert!(js_keys >= 5);

        for key in ["shortcutTaken", "urlInvalid", "downloadDirInvalid"] {
            assert!(settings.contains(&format!("'{key}'")), "settings.js: {key}");
            assert!(labels.contains_key(key), "labels: {key}");
        }
    }
}
