use cyrano_ai_support_session::{PointerObserver, PointerSnapshot, RequirementError};

/// Reads the global pointer position, its buttons' states and their press
/// counts on Windows, in the primary display's pixels, from its top-left
/// corner, which is the origin of the screen's coordinates. It counts every
/// press of the buttons, so that a press and its release that both come
/// between two polls, as a touchpad's tap makes them, still count. A poll
/// fails while Windows hides the buttons from the desktop app, which it does
/// while a program of a higher integrity level is in front: the AI support
/// session then ends a click step with the next button.
pub struct Win32PointerObserver {
    /// The listener that the observers of the process share, which runs
    /// while one of them lives.
    #[cfg(target_os = "windows")]
    raw_input_listener: std::sync::Arc<crate::raw_input_listener::RawInputListener>,
}

impl Win32PointerObserver {
    /// Starts counting the buttons' presses, on a thread of its own, unless
    /// another observer of the process counts them already, until the last
    /// of them is dropped.
    pub fn start() -> Result<Self, RequirementError> {
        platform::start()
    }
}

impl PointerObserver for Win32PointerObserver {
    fn pointer(&self) -> Result<PointerSnapshot, RequirementError> {
        platform::pointer(self)
    }
}

#[cfg(target_os = "windows")]
mod platform {
    use cyrano_ai_support_session::{PixelPoint, PointerSnapshot, PressCounts, RequirementError};
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext};
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetCursorPos, GetSystemMetrics, SM_SWAPBUTTON};

    use super::Win32PointerObserver;
    use crate::integrity_hides_buttons::integrity_hides_buttons;
    use crate::mouse_buttons::{MouseButtons, VIRTUAL_KEYS};
    use crate::raw_input_listener::RawInputListener;

    pub(super) fn start() -> Result<Win32PointerObserver, RequirementError> {
        Ok(Win32PointerObserver { raw_input_listener: RawInputListener::shared()? })
    }

    pub(super) fn pointer(win32_pointer_observer: &Win32PointerObserver) -> Result<PointerSnapshot, RequirementError> {
        // Another window of the process may have taken the raw input since.
        win32_pointer_observer.raw_input_listener.keep_registered();
        let mut position = POINT::default();
        // SAFETY: a plain write of the position. The thread is aware of each
        // display's DPI for the call alone, so that the position is in the
        // displays' own pixels: Windows makes unaware every thread of a
        // program that declares no awareness, as a test does, and scales the
        // position for it. Windows 11 knows the context. The error is read
        // at once, before restoring the context resets it.
        let read = unsafe {
            let previous_context = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let read = if GetCursorPos(&mut position) == 0 { Err(std::io::Error::last_os_error()) } else { Ok(()) };
            SetThreadDpiAwarenessContext(previous_context);
            read
        };
        // Windows refuses while another desktop takes the input, as the lock
        // screen and the prompts of User Account Control do.
        if let Err(error) = read {
            return Err(RequirementError::new(format!("Windows pointer: {error}")));
        }
        // Windows then shows every button up, which would hide every click.
        if integrity_hides_buttons() {
            return Err(RequirementError::new(
                "Windows pointer: the buttons are hidden while a program of a higher integrity level, such as one \
                 run as an administrator, is in front",
            ));
        }
        // SAFETY: a plain query of a system metric.
        let mouse_buttons = MouseButtons::of(unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0);
        // The most significant bit of the state says that the button is down.
        // SAFETY: plain queries of the buttons' states, with valid keys.
        let button_down = |button: usize| unsafe { GetAsyncKeyState(i32::from(VIRTUAL_KEYS[button])) } < 0;
        let press_counts = win32_pointer_observer.raw_input_listener.press_counts();
        Ok(PointerSnapshot {
            position: PixelPoint { x: f64::from(position.x), y: f64::from(position.y) },
            primary_button_down: button_down(mouse_buttons.primary),
            other_button_down: mouse_buttons.others.into_iter().any(button_down),
            press_counts: Some(PressCounts {
                primary: press_counts[mouse_buttons.primary],
                other: mouse_buttons
                    .others
                    .into_iter()
                    .fold(0, |other_presses, button| other_presses.wrapping_add(press_counts[button])),
            }),
        })
    }
}

#[cfg(not(target_os = "windows"))]
mod platform {
    use cyrano_ai_support_session::{PointerSnapshot, RequirementError};

    use super::Win32PointerObserver;

    pub(super) fn start() -> Result<Win32PointerObserver, RequirementError> {
        Err(RequirementError::new("the Win32 API is only on Windows"))
    }

    pub(super) fn pointer(_win32_pointer_observer: &Win32PointerObserver) -> Result<PointerSnapshot, RequirementError> {
        Err(RequirementError::new("the Win32 API is only on Windows"))
    }
}
