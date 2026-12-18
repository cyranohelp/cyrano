use std::time::Duration;

use cyrano_ai_support_session::{KeyObserver, RequirementError};

/// Sees the user's key presses on macOS: how long ago the session last
/// received one, which CoreGraphics keeps.
#[derive(Default)]
pub struct CoreGraphicsKeyObserver;

impl CoreGraphicsKeyObserver {
    pub fn new() -> Self {
        CoreGraphicsKeyObserver
    }
}

impl KeyObserver for CoreGraphicsKeyObserver {
    fn since_last_key_press(&self) -> Result<Option<Duration>, RequirementError> {
        platform::since_last_key_press()
    }
}

#[cfg(target_os = "macos")]
mod platform {
    use std::time::Duration;

    use cyrano_ai_support_session::RequirementError;

    /// `kCGEventSourceStateCombinedSessionState`: every source of the session.
    const COMBINED_SESSION_STATE: i32 = 0;
    /// `kCGEventKeyDown`.
    const KEY_DOWN: u32 = 10;

    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGEventSourceSecondsSinceLastEventType(source_state_id: i32, event_type: u32) -> f64;
    }

    pub(super) fn since_last_key_press() -> Result<Option<Duration>, RequirementError> {
        // SAFETY: a pure query, with a valid source state and event type.
        let seconds = unsafe { CGEventSourceSecondsSinceLastEventType(COMBINED_SESSION_STATE, KEY_DOWN) };
        // CoreGraphics counts from the session's start when no such event came.
        Ok(Duration::try_from_secs_f64(seconds).ok())
    }
}

#[cfg(not(target_os = "macos"))]
mod platform {
    use std::time::Duration;

    use cyrano_ai_support_session::RequirementError;

    pub(super) fn since_last_key_press() -> Result<Option<Duration>, RequirementError> {
        Err(RequirementError::new("the CoreGraphics key observer works on macOS only"))
    }
}
