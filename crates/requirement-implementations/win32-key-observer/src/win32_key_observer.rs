use std::time::Duration;

use cyrano_ai_support_session::{KeyObserver, RequirementError};

/// Sees the user's key presses on Windows: the keyboard's raw input, which
/// reaches a window of the desktop app whichever window is in front, but for
/// the windows of a program of a higher integrity level, such as one run as
/// an administrator, whose keys Windows hides from it. It keeps only when
/// the last press came.
pub struct Win32KeyObserver {
    /// The listener that the observers of the process share, which runs
    /// while one of them lives.
    #[cfg(target_os = "windows")]
    keyboard_raw_input_listener: std::sync::Arc<crate::keyboard_raw_input_listener::KeyboardRawInputListener>,
}

impl Win32KeyObserver {
    /// Starts listening to the keyboard, on a thread of its own, unless
    /// another observer of the process listens already, until the last of
    /// them is dropped.
    pub fn start() -> Result<Self, RequirementError> {
        platform::start()
    }
}

impl KeyObserver for Win32KeyObserver {
    fn since_last_key_press(&self) -> Result<Option<Duration>, RequirementError> {
        platform::since_last_key_press(self)
    }
}

#[cfg(target_os = "windows")]
mod platform {
    use std::time::Duration;

    use cyrano_ai_support_session::RequirementError;

    use super::Win32KeyObserver;
    use crate::keyboard_raw_input_listener::KeyboardRawInputListener;

    pub(super) fn start() -> Result<Win32KeyObserver, RequirementError> {
        Ok(Win32KeyObserver { keyboard_raw_input_listener: KeyboardRawInputListener::shared()? })
    }

    pub(super) fn since_last_key_press(
        win32_key_observer: &Win32KeyObserver,
    ) -> Result<Option<Duration>, RequirementError> {
        // Another window of the process may have taken the raw input since.
        win32_key_observer.keyboard_raw_input_listener.keep_registered();
        Ok(win32_key_observer.keyboard_raw_input_listener.last_key_press_at().map(|at| at.elapsed()))
    }
}

#[cfg(not(target_os = "windows"))]
mod platform {
    use std::time::Duration;

    use cyrano_ai_support_session::RequirementError;

    use super::Win32KeyObserver;

    pub(super) fn start() -> Result<Win32KeyObserver, RequirementError> {
        Err(RequirementError::new("the Win32 API is only on Windows"))
    }

    pub(super) fn since_last_key_press(
        _win32_key_observer: &Win32KeyObserver,
    ) -> Result<Option<Duration>, RequirementError> {
        Err(RequirementError::new("the Win32 API is only on Windows"))
    }
}
