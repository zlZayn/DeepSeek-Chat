mod commands;
mod constants;
mod diag;
mod downloads;
mod file_icon;
mod geometry;
mod hotkey;
mod i18n;
mod injected;
mod language;
#[cfg(target_os = "macos")]
mod macos_menu;
mod navigation;
mod settings;
mod settings_window;
mod tray;
mod window;
mod window_drag;

use tauri::Manager;
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_global_shortcut::ShortcutState;

use crate::constants::AUTOSTART_ARG;
use crate::settings::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if !has_flag(args, AUTOSTART_ARG) {
                window::show(app);
            }
        }))
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![AUTOSTART_ARG]),
        ))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed && !hotkey::is_recording() {
                        window::toggle_from_hotkey(app);
                    }
                })
                .build(),
        )
        .invoke_handler(tauri::generate_handler![
            commands::get_settings,
            commands::set_hotkey,
            commands::set_autostart,
            commands::set_language,
            commands::set_url,
            commands::set_download_dir,
            commands::pick_download_dir,
            commands::fit_settings_window,
            commands::hide_settings,
            commands::reset_settings,
            commands::set_shortcut_recording,
            commands::resize_download_overlay,
            commands::download_overlay_ready,
            window_drag::start_window_drag,
        ])
        .on_menu_event(|app, event| {
            #[cfg(target_os = "macos")]
            match event.id().as_ref() {
                crate::constants::MAC_MENU_SETTINGS => crate::settings_window::toggle(app),
                crate::constants::MAC_MENU_HIDE => window::hide(app),
                crate::constants::MAC_MENU_MINIMIZE => window::minimize(app),
                _ => {}
            }
            #[cfg(not(target_os = "macos"))]
            let _ = (app, event);
        })
        .setup(setup)
        .build(tauri::generate_context!())
        .expect("error while building application")
        .run(|app, event| match event {
            tauri::RunEvent::ExitRequested { api, code, .. } => {
                window::save_geometry(app);
                if window::keep_alive_on_reclaim(code) {
                    api.prevent_exit();
                }
            }
            tauri::RunEvent::Exit => window::save_geometry(app),
            #[cfg(target_os = "macos")]
            tauri::RunEvent::Reopen { .. } => window::show(app),
            _ => {}
        });
}

fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let handle = app.handle().clone();
    diag::init(&handle);
    let (settings, path) = settings::load_settings(&handle);
    app.manage(AppState::new(settings.clone(), path));

    sync_autostart(&handle, settings.autostart);
    #[cfg(target_os = "macos")]
    if let Err(err) = macos_menu::install(&handle) {
        diag::error(format!("failed to install macOS menu: {err}"));
    }
    tray::create(&handle)?;
    window::start_idle_watch(&handle);

    let launch_hidden = has_flag(std::env::args().skip(1), AUTOSTART_ARG);
    if !launch_hidden {
        window::create_main_window(&handle)?;
    }
    tray::refresh(&handle);

    if let Some(accelerator) = settings.hotkey.as_deref() {
        if let Err(err) = hotkey::register(&handle, accelerator) {
            diag::error(format!(
                "failed to register saved shortcut {accelerator}: {:?}",
                err.code()
            ));
        }
    }
    Ok(())
}

fn sync_autostart(handle: &tauri::AppHandle, enabled: bool) {
    let autolaunch = handle.autolaunch();
    if enabled {
        // Rewrite the login item so it tracks the current executable path.
        if let Err(err) = autolaunch.enable() {
            diag::error(format!("failed to enable autostart at launch: {err}"));
        }
    } else if autolaunch.is_enabled().unwrap_or(false) {
        if let Err(err) = autolaunch.disable() {
            diag::error(format!("failed to disable autostart at launch: {err}"));
        }
    }
}

fn has_flag<I, S>(args: I, flag: &str) -> bool
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    args.into_iter().any(|arg| arg.as_ref() == flag)
}
