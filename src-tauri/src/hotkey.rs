use tauri::AppHandle;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Invalid,
    Unavailable,
}

impl Error {
    pub fn code(self) -> &'static str {
        match self {
            Self::Invalid => "invalid",
            Self::Unavailable => "unavailable",
        }
    }
}

pub fn validate(accelerator: &str) -> Result<(), Error> {
    accelerator
        .parse::<Shortcut>()
        .map(|_| ())
        .map_err(|_| Error::Invalid)
}

pub fn register(app: &AppHandle, accelerator: &str) -> Result<(), Error> {
    validate(accelerator)?;
    app.global_shortcut().register(accelerator).map_err(|err| {
        eprintln!("failed to register shortcut {accelerator}: {err}");
        Error::Unavailable
    })
}

pub fn unregister(app: &AppHandle, accelerator: Option<&str>) {
    if let Some(accelerator) = accelerator {
        let _ = app.global_shortcut().unregister(accelerator);
    }
}

/// Swap the active shortcut, restoring the previous one if registration fails.
pub fn replace(
    app: &AppHandle,
    previous: Option<&str>,
    next: Option<&str>,
) -> Result<(), Error> {
    if previous == next {
        return Ok(());
    }
    unregister(app, previous);
    if let Some(next) = next {
        if let Err(err) = register(app, next) {
            if let Some(previous) = previous {
                let _ = app.global_shortcut().register(previous);
            }
            return Err(err);
        }
    }
    Ok(())
}
