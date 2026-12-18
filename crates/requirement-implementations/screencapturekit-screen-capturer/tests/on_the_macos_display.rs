//! Tests against the macOS display: the process that runs them needs the
//! Screen Recording permission, which the QA's runner grants.
//! `scripts/display-tests.sh` runs them, one at a time, since one of them
//! covers the screen.
#![cfg(target_os = "macos")]

use std::ffi::c_void;
use std::process::{Child, Command};
use std::time::{Duration, Instant};

use cyrano_ai_support_session::{ScreenCapturer, Screenshot};
use cyrano_screencapturekit_screen_capturer::ScreenCaptureKitScreenCapturer;

/// How long the window that covers the screen may take to appear.
const WINDOW_TIMEOUT: Duration = Duration::from_secs(10);
/// How far a channel of a captured colour may be from the window's: the
/// capture goes through the display's colour space, and back to sRGB.
const CHANNEL_TOLERANCE: u8 = 3;

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGMainDisplayID() -> u32;
    fn CGDisplayCopyDisplayMode(display: u32) -> *mut c_void;
    fn CGDisplayModeGetWidth(mode: *const c_void) -> usize;
    fn CGDisplayModeGetPixelWidth(mode: *const c_void) -> usize;
    fn CGDisplayModeGetPixelHeight(mode: *const c_void) -> usize;
    fn CGDisplayModeRelease(mode: *mut c_void);
}

/// The main display's mode: its width and height in pixels, and its width in
/// points.
fn main_display_mode() -> (usize, usize, usize) {
    // SAFETY: plain reads of the main display's current mode, which is
    // released once read.
    unsafe {
        let mode = CGDisplayCopyDisplayMode(CGMainDisplayID());
        assert!(!mode.is_null(), "the main display has no mode");
        let sizes = (CGDisplayModeGetPixelWidth(mode), CGDisplayModeGetPixelHeight(mode), CGDisplayModeGetWidth(mode));
        CGDisplayModeRelease(mode);
        sizes
    }
}

/// A borderless window of one sRGB colour above everything on the screen,
/// shown by another process, `osascript`: the capturer leaves out the windows
/// of its own. It closes when dropped.
struct CoveringWindow {
    osascript: Child,
}

impl CoveringWindow {
    fn open([red, green, blue]: [u8; 3]) -> CoveringWindow {
        let script = format!(
            "ObjC.import('Cocoa');
            $.NSApplication.sharedApplication.setActivationPolicy($.NSApplicationActivationPolicyAccessory);
            var window = $.NSWindow.alloc.initWithContentRectStyleMaskBackingDefer(
                $.NSScreen.mainScreen.frame, $.NSWindowStyleMaskBorderless, $.NSBackingStoreBuffered, false);
            window.backgroundColor = $.NSColor.colorWithSRGBRedGreenBlueAlpha({red} / 255, {green} / 255, {blue} / 255, 1);
            window.level = $.NSScreenSaverWindowLevel;
            window.orderFrontRegardless;
            $.NSRunLoop.currentRunLoop.runUntilDate($.NSDate.dateWithTimeIntervalSinceNow(60));"
        );
        let osascript = Command::new("osascript").args(["-l", "JavaScript", "-e", &script]).spawn().unwrap();
        CoveringWindow { osascript }
    }
}

impl Drop for CoveringWindow {
    fn drop(&mut self) {
        let _ = self.osascript.kill();
        let _ = self.osascript.wait();
    }
}

/// The colours a little inside two opposite corners of the screenshot.
fn corner_colours(screenshot: &Screenshot) -> [[u8; 3]; 2] {
    let colour_at = |x: u32, y: u32| {
        let offset = ((y * screenshot.width + x) * 4) as usize;
        [screenshot.rgba[offset], screenshot.rgba[offset + 1], screenshot.rgba[offset + 2]]
    };
    [colour_at(8, 8), colour_at(screenshot.width - 9, screenshot.height - 9)]
}

fn is_near(colour: [u8; 3], expected: [u8; 3]) -> bool {
    colour
        .iter()
        .zip(expected)
        .all(|(channel, expected_channel)| channel.abs_diff(expected_channel) <= CHANNEL_TOLERANCE)
}

#[test]
#[ignore = "needs the macOS display and Screen Recording: scripts/display-tests.sh runs it"]
fn a_screenshot_shows_the_colour_of_a_window_that_covers_the_screen() {
    // Setup SUT
    let screen_capturer = ScreenCaptureKitScreenCapturer::new();

    // Exercise
    let colour = [0x35, 0x59, 0x7A];
    let covering_window = CoveringWindow::open(colour);
    // The window appears once osascript has started: until then, the
    // screenshots show the desktop.
    let deadline = Instant::now() + WINDOW_TIMEOUT;
    let mut screenshot = screen_capturer.capture().unwrap();
    while !corner_colours(&screenshot).iter().all(|corner| is_near(*corner, colour)) && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(200));
        screenshot = screen_capturer.capture().unwrap();
    }
    drop(covering_window);

    // Verify
    let corner_colours = corner_colours(&screenshot);
    assert!(corner_colours.iter().all(|corner| is_near(*corner, colour)), "the corners are {corner_colours:?}");
}

#[test]
#[ignore = "needs the macOS display and Screen Recording: scripts/display-tests.sh runs it"]
fn a_screenshot_is_as_large_as_the_main_display_in_pixels() {
    // Setup SUT
    let screen_capturer = ScreenCaptureKitScreenCapturer::new();

    // Exercise
    let screenshot = screen_capturer.capture().unwrap();

    // Verify
    let (pixel_width, pixel_height, point_width) = main_display_mode();
    assert_eq!(
        (screenshot.width, screenshot.height, screenshot.scale_factor),
        (pixel_width as u32, pixel_height as u32, pixel_width as f64 / point_width as f64)
    );
}
