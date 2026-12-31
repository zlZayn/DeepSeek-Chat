//! Start a native window drag from a real left mouse-down on macOS.
//!
//! Tauri's `start_dragging` reaches the main loop after the mouse-down has been
//! handled, so `NSApp.currentEvent` can be missing or a stale activation event
//! (tauri-apps/tauri#6568); tao then refuses to drag or moves the window to the
//! pointer. This command checks the current event and otherwise synthesizes a
//! left mouse-down at the pointer inside the window before asking AppKit to
//! drag it. Off macOS the command is a no-op; those platforms keep their
//! existing drag path.
#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

/// `NSEventType` raw values used by the drag decision.
const LEFT_MOUSE_DOWN: usize = 1;
const LEFT_MOUSE_DRAGGED: usize = 6;

/// The parts of `NSApp.currentEvent` the decision reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CurrentEvent {
    kind: usize,
    window_number: isize,
}

/// What to hand to `performWindowDragWithEvent:`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DragStart {
    /// The left button is already up: it was a click, not a drag.
    Skip,
    /// The current event is this window's own left mouse-down or drag.
    CurrentEvent,
    /// Anything else (an activation event, another window's event, none):
    /// synthesize a left mouse-down at the pointer in this window.
    SynthesizedMouseDown,
}

fn drag_start(
    left_button_down: bool,
    current: Option<CurrentEvent>,
    this_window: isize,
) -> DragStart {
    if !left_button_down {
        return DragStart::Skip;
    }
    match current {
        Some(CurrentEvent {
            kind: LEFT_MOUSE_DOWN | LEFT_MOUSE_DRAGGED,
            window_number,
        }) if window_number == this_window => DragStart::CurrentEvent,
        _ => DragStart::SynthesizedMouseDown,
    }
}

/// Start dragging the calling local webview's window.
#[tauri::command]
pub fn start_window_drag(window: tauri::WebviewWindow) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        let target = window.clone();
        window
            .run_on_main_thread(move || {
                if let Err(err) = macos::drag_from_mouse_down(&target) {
                    crate::diag::error(format!("failed to start window drag: {err}"));
                }
            })
            .map_err(|err| err.to_string())
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = window;
        Ok(())
    }
}

#[cfg(target_os = "macos")]
mod macos {
    use objc2::rc::Retained;
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSApplication, NSEvent, NSEventType, NSWindow};
    use objc2_foundation::{NSPoint, NSProcessInfo};

    use super::{drag_start, CurrentEvent, DragStart};

    const _: () = assert!(NSEventType::LeftMouseDown.0 == super::LEFT_MOUSE_DOWN);
    const _: () = assert!(NSEventType::LeftMouseDragged.0 == super::LEFT_MOUSE_DRAGGED);

    /// Must run on the main thread.
    pub(super) fn drag_from_mouse_down(window: &tauri::WebviewWindow) -> Result<(), String> {
        let mtm = MainThreadMarker::new().ok_or("not on the main thread")?;
        let ns_window_ptr = window
            .ns_window()
            .map_err(|err| format!("ns_window unavailable: {err}"))?;
        if ns_window_ptr.is_null() {
            return Err("ns_window is null".into());
        }
        // SAFETY: `ns_window_ptr` is the live AppKit window Tauri exposes for
        // this WebviewWindow, checked non-null, borrowed for this call only.
        let ns_window: &NSWindow = unsafe { &*(ns_window_ptr as *const NSWindow) };
        let this_window = ns_window.windowNumber();
        let current: Option<Retained<NSEvent>> =
            NSApplication::sharedApplication(mtm).currentEvent();
        let current_info = current.as_ref().map(|event| CurrentEvent {
            kind: event.r#type().0,
            window_number: event.windowNumber(),
        });
        let left_button_down = NSEvent::pressedMouseButtons() & 1 != 0;

        match drag_start(left_button_down, current_info, this_window) {
            DragStart::Skip => Ok(()),
            DragStart::CurrentEvent => {
                let event = current.as_ref().ok_or("current event vanished")?;
                ns_window.performWindowDragWithEvent(event);
                Ok(())
            }
            DragStart::SynthesizedMouseDown => {
                let point = ns_window.mouseLocationOutsideOfEventStream();
                let event = NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
                    NSEventType::LeftMouseDown,
                    NSPoint::new(point.x, point.y),
                    NSEvent::modifierFlags_class(),
                    NSProcessInfo::processInfo().systemUptime(),
                    this_window,
                    None,
                    0,
                    1,
                    1.0,
                )
                .ok_or("could not create a mouse-down event")?;
                ns_window.performWindowDragWithEvent(&event);
                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const THIS: isize = 4242;
    /// `NSEventTypeAppKitDefined`: what tauri-apps/tauri#6568 observed as the
    /// current event when `start_dragging` arrived.
    const APPKIT_DEFINED: usize = 13;

    fn event(kind: usize, window_number: isize) -> Option<CurrentEvent> {
        Some(CurrentEvent {
            kind,
            window_number,
        })
    }

    #[test]
    fn released_button_never_drags() {
        for current in [None, event(LEFT_MOUSE_DOWN, THIS), event(APPKIT_DEFINED, 0)] {
            assert_eq!(drag_start(false, current, THIS), DragStart::Skip);
        }
    }

    #[test]
    fn own_mouse_down_or_drag_is_used_as_is() {
        assert_eq!(
            drag_start(true, event(LEFT_MOUSE_DOWN, THIS), THIS),
            DragStart::CurrentEvent
        );
        assert_eq!(
            drag_start(true, event(LEFT_MOUSE_DRAGGED, THIS), THIS),
            DragStart::CurrentEvent
        );
    }

    #[test]
    fn stale_or_foreign_events_drag_from_the_pointer() {
        for current in [
            event(APPKIT_DEFINED, THIS),
            event(APPKIT_DEFINED, 0),
            event(LEFT_MOUSE_DOWN, THIS + 1),
            Some(CurrentEvent {
                kind: 0x15,
                window_number: THIS,
            }),
            None,
        ] {
            assert_eq!(
                drag_start(true, current, THIS),
                DragStart::SynthesizedMouseDown
            );
        }
    }
}
