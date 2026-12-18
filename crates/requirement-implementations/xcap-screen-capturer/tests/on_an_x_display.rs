//! Tests against the X display of `DISPLAY`. `scripts/display-tests.sh` runs
//! them under Xvfb, one at a time, since one of them paints the screen.
#![cfg(target_os = "linux")]

use cyrano_ai_support_session::ScreenCapturer;
use cyrano_xcap_screen_capturer::XcapScreenCapturer;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{ChangeWindowAttributesAux, ConnectionExt as _};

#[test]
#[ignore = "needs an X display: scripts/display-tests.sh runs it under Xvfb"]
fn a_screenshot_shows_the_colour_that_fills_the_screen() {
    // Setup SUT
    let (connection, screen_number) = x11rb::connect(None).unwrap();
    let root = connection.setup().roots[screen_number].root;
    let screen_capturer = XcapScreenCapturer::new();

    // Exercise
    // The root window's background, as a pixel of the 24-bit TrueColor
    // visual that Xvfb gives it: 0xRRGGBB.
    let background = ChangeWindowAttributesAux::new().background_pixel(0x35_59_7A);
    connection.change_window_attributes(root, &background).unwrap();
    connection.clear_area(false, root, 0, 0, 0, 0).unwrap();
    // A round trip: the server has painted the screen before it answers.
    connection.get_input_focus().unwrap().reply().unwrap();
    let screenshot = screen_capturer.capture().unwrap();

    // Verify
    // The corners, where the pointer is not drawn.
    let last_pixel = screenshot.rgba.len() - 4;
    assert_eq!(
        (&screenshot.rgba[..4], &screenshot.rgba[last_pixel..]),
        (&[0x35, 0x59, 0x7A, 0xFF][..], &[0x35, 0x59, 0x7A, 0xFF][..])
    );
}

#[test]
#[ignore = "needs an X display: scripts/display-tests.sh runs it under Xvfb"]
fn a_screenshot_is_as_large_as_the_screen() {
    // Setup SUT
    let (connection, screen_number) = x11rb::connect(None).unwrap();
    let screen = &connection.setup().roots[screen_number];
    let screen_capturer = XcapScreenCapturer::new();

    // Exercise
    let screenshot = screen_capturer.capture().unwrap();

    // Verify
    assert_eq!(
        (screenshot.width, screenshot.height, screenshot.scale_factor),
        (u32::from(screen.width_in_pixels), u32::from(screen.height_in_pixels), 1.0)
    );
}
