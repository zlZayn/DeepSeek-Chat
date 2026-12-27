mod commands;
mod constants;
mod downloads;
mod geometry;
mod hotkey;
mod i18n;
mod injected;
mod navigation;
mod settings;
mod settings_window;
mod tray;
mod window;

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
                    if event.state() == ShortcutState::Pressed {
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
            commands::fit_settings_window,
            commands::hide_settings,
            commands::reset_settings,
        ])
        .setup(setup)
        .build(tauri::generate_context!())
        .expect("error while building application")
        .run(|app, event| {
            if let tauri::RunEvent::ExitRequested { .. } = event {
                window::save_geometry(app);
            }
        });
}

fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let handle = app.handle().clone();
    let (settings, path) = settings::load_settings(&handle);
    app.manage(AppState::new(settings.clone(), path));

    sync_autostart(&handle, settings.autostart);
    tray::create(&handle)?;

    let launch_hidden = has_flag(std::env::args().skip(1), AUTOSTART_ARG);
    window::create_main_window(&handle, !launch_hidden)?;
    tray::refresh(&handle);

    if let Some(accelerator) = settings.hotkey.as_deref() {
        if let Err(err) = hotkey::register(&handle, accelerator) {
            eprintln!("failed to register saved shortcut {accelerator}: {:?}", err.code());
        }
    }
    Ok(())
}

fn sync_autostart(handle: &tauri::AppHandle, enabled: bool) {
    let autolaunch = handle.autolaunch();
    if enabled {
        // Rewrite the registry entry so it tracks the current executable path.
        let _ = autolaunch.enable();
    } else if autolaunch.is_enabled().unwrap_or(false) {
        let _ = autolaunch.disable();
    }
}

fn has_flag<I, S>(args: I, flag: &str) -> bool
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    args.into_iter().any(|arg| arg.as_ref() == flag)
}
