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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_command_and_option_modifiers() {
        for accelerator in [
            "Ctrl+Alt+K",
            "Command+K",
            "Command+Shift+K",
            "Command+Option+Space",
            "Command+,",
        ] {
            assert_eq!(validate(accelerator), Ok(()), "{accelerator}");
        }
        assert_eq!(validate("NotAKey"), Err(Error::Invalid));
    }
}
