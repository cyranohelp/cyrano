//! Reads the pointer with CoreGraphics, which needs no permission. On other
//! systems this crate has nothing to offer and is never selected.

use cyrano_ai_support_session::{PixelPoint, PointerObserver, PointerSnapshot, RequirementError};

/// Reads the global pointer position and its buttons' states on macOS.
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
        let (primary_button_down, other_button_down) = platform::buttons_down();
        // Read at every call, like the screenshot's: the user may change the
        // primary display, or its resolution, while the desktop app runs.
        let scale_factor = platform::primary_display_scale_factor()?;
        Ok(PointerSnapshot {
            position: PixelPoint { x: location.0 * scale_factor, y: location.1 * scale_factor },
            primary_button_down,
            other_button_down,
        })
    }
}

#[cfg(target_os = "macos")]
mod platform {
    use std::ffi::c_void;

    use cyrano_ai_support_session::RequirementError;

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

    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGEventSourceButtonState(state_id: i32, button: u32) -> bool;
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

    pub(super) fn primary_display_scale_factor() -> Result<f64, RequirementError> {
        Err(RequirementError::new("CoreGraphics is only on macOS"))
    }
}
