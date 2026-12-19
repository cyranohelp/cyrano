//! Tests against the macOS display, which post mouse events: the process
//! that runs them needs the permission to post events, which the QA's runner
//! grants. `scripts/display-tests.sh` runs them, one at a time, since they
//! move the pointer and press its buttons.
#![cfg(target_os = "macos")]

use std::ffi::c_void;
use std::time::{Duration, Instant};

use cyrano_ai_support_session::{PixelPoint, PointerObserver, PointerSnapshot, PressCounts, RequirementError};
use cyrano_coregraphics_pointer_observer::CoreGraphicsPointerObserver;

/// How long a posted event may take to reach the pointer's state.
const EVENT_DELIVERY_TIMEOUT: Duration = Duration::from_secs(2);

/// `kCGEventLeftMouseDown`, `kCGEventLeftMouseUp`, `kCGEventMouseMoved`,
/// `kCGEventOtherMouseDown` and `kCGEventOtherMouseUp`.
const LEFT_MOUSE_DOWN: u32 = 1;
const LEFT_MOUSE_UP: u32 = 2;
const MOUSE_MOVED: u32 = 5;
const OTHER_MOUSE_DOWN: u32 = 25;
const OTHER_MOUSE_UP: u32 = 26;
/// `kCGMouseButtonLeft` and `kCGMouseButtonCenter`.
const LEFT_BUTTON: u32 = 0;
const CENTER_BUTTON: u32 = 2;
/// `kCGHIDEventTap`: where the events of the mouse itself enter.
const HID_EVENT_TAP: u32 = 0;

#[repr(C)]
struct CGPoint {
    x: f64,
    y: f64,
}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGEventCreateMouseEvent(source: *const c_void, mouse_type: u32, location: CGPoint, button: u32) -> *mut c_void;
    fn CGEventPost(tap: u32, event: *const c_void);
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

/// Posts a mouse event of `mouse_type`, of `button`, at `(x, y)`, in points.
fn post_mouse_event(mouse_type: u32, button: u32, x: f64, y: f64) {
    // SAFETY: a null source makes a plain event, which is released once
    // posted.
    unsafe {
        let event = CGEventCreateMouseEvent(std::ptr::null(), mouse_type, CGPoint { x, y }, button);
        assert!(!event.is_null(), "CoreGraphics made no mouse event");
        CGEventPost(HID_EVENT_TAP, event);
        CFRelease(event);
    }
}

/// The primary display's pixels per point, which the runner's display decides.
fn primary_display_scale_factor() -> f64 {
    // SAFETY: the mode of the main display, released once its widths are
    // read.
    unsafe {
        let mode = CGDisplayCopyDisplayMode(CGMainDisplayID());
        assert!(!mode.is_null(), "CoreGraphics gave no mode of the primary display");
        let scale_factor = CGDisplayModeGetPixelWidth(mode) as f64 / CGDisplayModeGetWidth(mode) as f64;
        CGDisplayModeRelease(mode);
        scale_factor
    }
}

/// The pointer once it is `expected`, or as it is when the posted events have
/// had time enough to arrive: CoreGraphics delivers them asynchronously.
/// Without its press counts, which count every press of the session, the
/// runner's own included: the last test checks them.
fn pointer_once(
    pointer_observer: &CoreGraphicsPointerObserver,
    expected: PointerSnapshot,
) -> Result<PointerSnapshot, RequirementError> {
    let deadline = Instant::now() + EVENT_DELIVERY_TIMEOUT;
    loop {
        let pointer_snapshot = pointer_observer
            .pointer()
            .map(|pointer_snapshot| PointerSnapshot { press_counts: None, ..pointer_snapshot });
        if pointer_snapshot.as_ref() == Ok(&expected) || Instant::now() >= deadline {
            return pointer_snapshot;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// The press counts once they differ from `press_counts`, or as they are when
/// the posted events have had time enough to arrive.
fn press_counts_after(
    pointer_observer: &CoreGraphicsPointerObserver,
    press_counts: PressCounts,
) -> Option<PressCounts> {
    let deadline = Instant::now() + EVENT_DELIVERY_TIMEOUT;
    loop {
        let current_press_counts =
            pointer_observer.pointer().ok().and_then(|pointer_snapshot| pointer_snapshot.press_counts);
        if current_press_counts != Some(press_counts) || Instant::now() >= deadline {
            return current_press_counts;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
#[ignore = "needs the macOS display and posted events: scripts/display-tests.sh runs it"]
fn a_pressed_left_button_is_seen_down_where_the_pointer_is_in_pixels() {
    // Setup SUT
    let pointer_observer = CoreGraphicsPointerObserver::new();

    // Exercise
    post_mouse_event(MOUSE_MOVED, LEFT_BUTTON, 300.0, 200.0);
    post_mouse_event(LEFT_MOUSE_DOWN, LEFT_BUTTON, 300.0, 200.0);
    let scale_factor = primary_display_scale_factor();
    let expected = PointerSnapshot {
        position: PixelPoint { x: 300.0 * scale_factor, y: 200.0 * scale_factor },
        primary_button_down: true,
        other_button_down: false,
        press_counts: None,
    };
    let pointer_snapshot = pointer_once(&pointer_observer, expected);
    // Released at once, so that the next test starts with the button up.
    post_mouse_event(LEFT_MOUSE_UP, LEFT_BUTTON, 300.0, 200.0);

    // Verify
    assert_eq!(pointer_snapshot, Ok(expected));
}

#[test]
#[ignore = "needs the macOS display and posted events: scripts/display-tests.sh runs it"]
fn a_released_left_button_is_seen_up_where_the_pointer_is_in_pixels() {
    // Setup SUT
    let pointer_observer = CoreGraphicsPointerObserver::new();

    // Exercise
    post_mouse_event(MOUSE_MOVED, LEFT_BUTTON, 400.0, 250.0);
    post_mouse_event(LEFT_MOUSE_DOWN, LEFT_BUTTON, 400.0, 250.0);
    post_mouse_event(LEFT_MOUSE_UP, LEFT_BUTTON, 400.0, 250.0);
    let scale_factor = primary_display_scale_factor();
    let expected = PointerSnapshot {
        position: PixelPoint { x: 400.0 * scale_factor, y: 250.0 * scale_factor },
        primary_button_down: false,
        other_button_down: false,
        press_counts: None,
    };
    let pointer_snapshot = pointer_once(&pointer_observer, expected);

    // Verify
    assert_eq!(pointer_snapshot, Ok(expected));
}

// The center button stands for every button but the left: a posted right
// press would open a context menu under the pointer, which would stay open
// over the screen of the tests that follow.
#[test]
#[ignore = "needs the macOS display and posted events: scripts/display-tests.sh runs it"]
fn a_pressed_center_button_is_seen_as_another_button_down_where_the_pointer_is_in_pixels() {
    // Setup SUT
    let pointer_observer = CoreGraphicsPointerObserver::new();

    // Exercise
    post_mouse_event(MOUSE_MOVED, LEFT_BUTTON, 350.0, 220.0);
    post_mouse_event(OTHER_MOUSE_DOWN, CENTER_BUTTON, 350.0, 220.0);
    let scale_factor = primary_display_scale_factor();
    let expected = PointerSnapshot {
        position: PixelPoint { x: 350.0 * scale_factor, y: 220.0 * scale_factor },
        primary_button_down: false,
        other_button_down: true,
        press_counts: None,
    };
    let pointer_snapshot = pointer_once(&pointer_observer, expected);
    // Released at once, so that the next test starts with the button up.
    post_mouse_event(OTHER_MOUSE_UP, CENTER_BUTTON, 350.0, 220.0);

    // Verify
    assert_eq!(pointer_snapshot, Ok(expected));
}

#[test]
#[ignore = "needs the macOS display and posted events: scripts/display-tests.sh runs it"]
fn a_left_click_between_two_snapshots_adds_one_to_the_primary_press_count() {
    // Setup SUT
    let pointer_observer = CoreGraphicsPointerObserver::new();
    post_mouse_event(MOUSE_MOVED, LEFT_BUTTON, 320.0, 210.0);
    let press_counts_before = pointer_observer.pointer().unwrap().press_counts.unwrap();

    // Exercise
    post_mouse_event(LEFT_MOUSE_DOWN, LEFT_BUTTON, 320.0, 210.0);
    post_mouse_event(LEFT_MOUSE_UP, LEFT_BUTTON, 320.0, 210.0);
    let press_counts_after = press_counts_after(&pointer_observer, press_counts_before);

    // Verify
    assert_eq!(
        press_counts_after,
        Some(PressCounts { primary: press_counts_before.primary.wrapping_add(1), other: press_counts_before.other })
    );
}
