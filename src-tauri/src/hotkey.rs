use std::sync::Mutex;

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

struct State {
    recording: bool,
    desired: Option<String>,
    registered: Option<String>,
}

static STATE: Mutex<State> = Mutex::new(State {
    recording: false,
    desired: None,
    registered: None,
});

// Mutating operations run on the main thread: synchronous Tauri commands,
// setup, and `run_on_main_thread` cleanup from background hide paths.
fn state() -> std::sync::MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|err| err.into_inner())
}

pub fn validate(accelerator: &str) -> Result<(), Error> {
    accelerator
        .parse::<Shortcut>()
        .map(|_| ())
        .map_err(|_| Error::Invalid)
}

fn register_os(app: &AppHandle, accelerator: &str) -> Result<(), Error> {
    validate(accelerator)?;
    app.global_shortcut().register(accelerator).map_err(|err| {
        crate::diag::error(format!("failed to register shortcut {accelerator}: {err}"));
        Error::Unavailable
    })
}

fn unregister_os(app: &AppHandle, accelerator: &str) {
    let _ = app.global_shortcut().unregister(accelerator);
}

pub fn register(app: &AppHandle, accelerator: &str) -> Result<(), Error> {
    let result = register_os(app, accelerator);
    let mut st = state();
    st.desired = Some(accelerator.to_owned());
    if result.is_ok() {
        st.registered = Some(accelerator.to_owned());
    }
    result
}

pub fn unregister(app: &AppHandle, accelerator: Option<&str>) {
    let current = state().registered.clone();
    if let Some(accelerator) = accelerator {
        unregister_os(app, accelerator);
    }
    if let Some(current) = current {
        if Some(current.as_str()) != accelerator {
            unregister_os(app, &current);
        }
    }
    let mut st = state();
    st.registered = None;
    st.desired = None;
}

pub fn is_recording() -> bool {
    state().recording
}

/// While recording, release the active shortcut so the OS delivers the keys to
/// the settings page instead of toggling the window, then restore the desired
/// shortcut afterwards.
pub fn set_recording(app: &AppHandle, active: bool) {
    if active {
        suspend(app);
    } else {
        resume(app);
    }
}

fn suspend(app: &AppHandle) {
    let registered = {
        let mut st = state();
        if st.recording {
            return;
        }
        st.recording = true;
        st.registered.clone()
    };
    if let Some(accelerator) = registered {
        unregister_os(app, &accelerator);
        let mut st = state();
        if st.registered.as_deref() == Some(accelerator.as_str()) {
            st.registered = None;
        }
    }
}

fn resume(app: &AppHandle) {
    let (registered, desired) = {
        let mut st = state();
        if !st.recording {
            return;
        }
        st.recording = false;
        (st.registered.clone(), st.desired.clone())
    };
    if registered == desired {
        return;
    }
    if let Some(registered) = registered {
        unregister_os(app, &registered);
        let mut st = state();
        if st.registered.as_deref() == Some(registered.as_str()) {
            st.registered = None;
        }
    }
    if let Some(desired) = desired {
        if register_os(app, &desired).is_ok() {
            let mut st = state();
            if st.desired.as_deref() == Some(desired.as_str()) {
                st.registered = Some(desired);
            }
        }
    }
}

/// Swap the active shortcut, restoring the previous one if registration fails.
/// During recording the old shortcut is suspended; the new one is stored (and
/// registered) so stopping recording leaves the saved shortcut active.
pub fn replace(app: &AppHandle, previous: Option<&str>, next: Option<&str>) -> Result<(), Error> {
    if previous == next {
        let should_restore = {
            let st = state();
            !st.recording && st.registered.is_none() && next.is_some()
        };
        if should_restore {
            let next = next.unwrap_or_default();
            register_os(app, next)?;
            let mut st = state();
            st.desired = Some(next.to_owned());
            st.registered = Some(next.to_owned());
        }
        return Ok(());
    }
    let registered = state().registered.clone();
    if let Some(previous) = previous {
        unregister_os(app, previous);
    }
    if let Some(registered) = registered {
        if Some(registered.as_str()) != previous {
            unregister_os(app, &registered);
        }
        let mut st = state();
        if st.registered.as_deref() == Some(registered.as_str()) {
            st.registered = None;
        }
    }
    if let Some(next) = next {
        if let Err(err) = register_os(app, next) {
            if let Some(previous) = previous {
                if register_os(app, previous).is_ok() {
                    let mut st = state();
                    st.registered = Some(previous.to_owned());
                }
            }
            return Err(err);
        }
        let mut st = state();
        st.desired = Some(next.to_owned());
        st.registered = Some(next.to_owned());
        Ok(())
    } else {
        let mut st = state();
        st.desired = None;
        st.registered = None;
        Ok(())
    }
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
