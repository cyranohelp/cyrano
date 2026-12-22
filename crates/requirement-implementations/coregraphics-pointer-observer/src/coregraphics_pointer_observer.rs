//! Reads the pointer with CoreGraphics, which needs no permission. On other
//! systems this crate has nothing to offer and is never selected.

use cyrano_ai_support_session::{PixelPoint, PointerObserver, PointerSnapshot, RequirementError};

/// Reads the global pointer position, its buttons' states and their press
/// counts on macOS. CoreGraphics reads the session's own state of the
/// buttons, which no application in front hides from another: a poll fails
/// only when the primary display is gone.
#[derive(Default)]
pub struct CoreGraphicsPointerObserver;

impl CoreGraphicsPointerObserver {
    pub fn new() -> Self {
        CoreGraphicsPointerObserver
    }
}

impl PointerObserver for CoreGraphicsPointerObserver {
    fn pointer(&self) -> Result<PointerSnapshot, RequirementError> {
        let location = platform::pointer_location()?;
        // The counts before the buttons: a press that comes between the two
        // reads then shows as a button down at the old count, an ordinary
        // press, and never as a count gone up with the button still up,
        // which would be taken for a whole click before its release.
        let press_counts = platform::press_counts();
        let (primary_button_down, other_button_down) = platform::buttons_down();
        // Read at every call, like the screenshot's: the user may change the
        // primary display, or its resolution, while the desktop app runs.
        let scale_factor = platform::primary_display_scale_factor()?;
        Ok(PointerSnapshot {
            position: PixelPoint { x: location.0 * scale_factor, y: location.1 * scale_factor },
            primary_button_down,
            other_button_down,
            press_counts,
        })
    }
}

#[cfg(target_os = "macos")]
mod platform {
    use std::ffi::c_void;

    use cyrano_ai_support_session::{PressCounts, RequirementError};

    #[repr(C)]
    struct CGPoint {
        x: f64,
        y: f64,
    }

    /// `kCGEventSourceStateCombinedSessionState`.
    const COMBINED_SESSION_STATE: i32 = 0;
    /// `kCGMouseButtonLeft`, the primary button.
    const PRIMARY_BUTTON: u32 = 0;
    /// The other buttons of a five-button mouse, by their `CGMouseButton`
    /// numbers: `kCGMouseButtonRight`, `kCGMouseButtonCenter`, then the back
    /// and forward buttons on its side. CoreGraphics answers for one button at
    /// a time, at every poll, so the buttons that no ordinary mouse has are not
    /// asked.
    const OTHER_BUTTONS: [u32; 4] = [1, 2, 3, 4];
    /// The `CGEventType`s of the presses: `kCGEventLeftMouseDown`, of the
    /// primary button, and `kCGEventRightMouseDown` and
    /// `kCGEventOtherMouseDown`, of every other button.
    const PRIMARY_PRESS: u32 = 1;
    const RIGHT_PRESS: u32 = 3;
    const OTHER_PRESS: u32 = 25;

    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGEventSourceButtonState(state_id: i32, button: u32) -> bool;
        fn CGEventSourceCounterForEventType(state_id: i32, event_type: u32) -> u32;
        fn CGEventCreate(source: *const c_void) -> *mut c_void;
        fn CGEventGetLocation(event: *const c_void) -> CGPoint;
        fn CGMainDisplayID() -> u32;
        fn CGDisplayCopyDisplayMode(display: u32) -> *mut c_void;
        fn CGDisplayModeGetWidth(mode: *const c_void) -> usize;
        fn CGDisplayModeGetPixelWidth(mode: *const c_void) -> usize;
        fn CGDisplayModeRelease(mode: *mut c_void);
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFRelease(object: *const c_void);
    }

    /// The pointer's location in global points.
    pub(super) fn pointer_location() -> Result<(f64, f64), RequirementError> {
        // SAFETY: a null source asks for a new event with the current state;
        // the event is released once its location is read.
        let location = unsafe {
            let event = CGEventCreate(std::ptr::null());
            if event.is_null() {
                return Err(RequirementError::new("CoreGraphics gave no event to read the pointer from"));
            }
            let location = CGEventGetLocation(event);
            CFRelease(event);
            location
        };
        Ok((location.x, location.y))
    }

    /// Whether the primary button is down, and whether any other button is.
    pub(super) fn buttons_down() -> (bool, bool) {
        // SAFETY: plain queries of the buttons' states, with valid constants.
        let button_down = |button| unsafe { CGEventSourceButtonState(COMBINED_SESSION_STATE, button) };
        (button_down(PRIMARY_BUTTON), OTHER_BUTTONS.into_iter().any(button_down))
    }

    /// The presses of the buttons that the session has seen since it began,
    /// as CoreGraphics counts them for every application, synthetic ones
    /// included.
    pub(super) fn press_counts() -> Option<PressCounts> {
        // SAFETY: plain queries of the session's counters, with valid
        // constants.
        let count = |event_type| unsafe { CGEventSourceCounterForEventType(COMBINED_SESSION_STATE, event_type) };
        Some(PressCounts { primary: count(PRIMARY_PRESS), other: count(RIGHT_PRESS).wrapping_add(count(OTHER_PRESS)) })
    }

    /// The primary display's pixels per point, from its current mode: the
    /// pixels of its backing store over its width in points.
    pub(super) fn primary_display_scale_factor() -> Result<f64, RequirementError> {
        // SAFETY: the mode of the main display, released once its widths are
        // read.
        let (width_in_points, width_in_pixels) = unsafe {
            let mode = CGDisplayCopyDisplayMode(CGMainDisplayID());
            // CoreGraphics answers no mode for a display that is gone, as the
            // primary one may be while the displays change.
            if mode.is_null() {
                return Err(RequirementError::new("CoreGraphics gave no mode of the primary display"));
            }
            let widths = (CGDisplayModeGetWidth(mode), CGDisplayModeGetPixelWidth(mode));
            CGDisplayModeRelease(mode);
            widths
        };
        Ok(width_in_pixels as f64 / width_in_points as f64)
    }
}

#[cfg(not(target_os = "macos"))]
mod platform {
    use cyrano_ai_support_session::RequirementError;

    pub(super) fn pointer_location() -> Result<(f64, f64), RequirementError> {
        Err(RequirementError::new("CoreGraphics is only on macOS"))
    }

    pub(super) fn buttons_down() -> (bool, bool) {
        (false, false)
    }

    pub(super) fn press_counts() -> Option<cyrano_ai_support_session::PressCounts> {
        None
    }

    pub(super) fn primary_display_scale_factor() -> Result<f64, RequirementError> {
        Err(RequirementError::new("CoreGraphics is only on macOS"))
    }
}
