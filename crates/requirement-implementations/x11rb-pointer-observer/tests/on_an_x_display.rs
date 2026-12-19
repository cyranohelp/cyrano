//! Tests against the X display of `DISPLAY`. `scripts/display-tests.sh` runs
//! them under Xvfb, one at a time, since they move the display's pointer and
//! press its buttons.
#![cfg(target_os = "linux")]

use cyrano_ai_support_session::{PixelPoint, PointerObserver, PointerSnapshot};
use cyrano_x11rb_pointer_observer::X11rbPointerObserver;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{BUTTON_PRESS_EVENT, BUTTON_RELEASE_EVENT, ConnectionExt as _};
use x11rb::protocol::xtest::ConnectionExt as _;
use x11rb::{CURRENT_TIME, NONE};

const LEFT_BUTTON: u8 = 1;
const RIGHT_BUTTON: u8 = 3;

#[test]
#[ignore = "needs an X display: scripts/display-tests.sh runs it under Xvfb"]
fn a_pressed_left_button_is_seen_down_where_the_pointer_is() {
    // Setup SUT
    let (connection, screen_number) = x11rb::connect(None).unwrap();
    let root = connection.setup().roots[screen_number].root;
    let pointer_observer = X11rbPointerObserver::connect().unwrap();

    // Exercise
    connection.warp_pointer(NONE, root, 0, 0, 0, 0, 300, 200).unwrap();
    connection.xtest_fake_input(BUTTON_PRESS_EVENT, LEFT_BUTTON, CURRENT_TIME, root, 0, 0, 0).unwrap();
    // A round trip: the server has handled the requests before it answers.
    connection.get_input_focus().unwrap().reply().unwrap();
    let pointer_snapshot = pointer_observer.pointer();
    // Released at once, so that the next test starts with the button up.
    connection.xtest_fake_input(BUTTON_RELEASE_EVENT, LEFT_BUTTON, CURRENT_TIME, root, 0, 0, 0).unwrap();
    connection.get_input_focus().unwrap().reply().unwrap();

    // Verify
    assert_eq!(
        pointer_snapshot,
        Ok(PointerSnapshot {
            position: PixelPoint { x: 300.0, y: 200.0 },
            primary_button_down: true,
            other_button_down: false,
            press_counts: None
        })
    );
}

#[test]
#[ignore = "needs an X display: scripts/display-tests.sh runs it under Xvfb"]
fn a_released_left_button_is_seen_up_where_the_pointer_is() {
    // Setup SUT
    let (connection, screen_number) = x11rb::connect(None).unwrap();
    let root = connection.setup().roots[screen_number].root;
    let pointer_observer = X11rbPointerObserver::connect().unwrap();

    // Exercise
    connection.warp_pointer(NONE, root, 0, 0, 0, 0, 400, 250).unwrap();
    connection.xtest_fake_input(BUTTON_PRESS_EVENT, LEFT_BUTTON, CURRENT_TIME, root, 0, 0, 0).unwrap();
    connection.xtest_fake_input(BUTTON_RELEASE_EVENT, LEFT_BUTTON, CURRENT_TIME, root, 0, 0, 0).unwrap();
    // A round trip: the server has handled the requests before it answers.
    connection.get_input_focus().unwrap().reply().unwrap();
    let pointer_snapshot = pointer_observer.pointer();

    // Verify
    assert_eq!(
        pointer_snapshot,
        Ok(PointerSnapshot {
            position: PixelPoint { x: 400.0, y: 250.0 },
            primary_button_down: false,
            other_button_down: false,
            press_counts: None
        })
    );
}

#[test]
#[ignore = "needs an X display: scripts/display-tests.sh runs it under Xvfb"]
fn a_pressed_right_button_is_seen_as_another_button_down_where_the_pointer_is() {
    // Setup SUT
    let (connection, screen_number) = x11rb::connect(None).unwrap();
    let root = connection.setup().roots[screen_number].root;
    let pointer_observer = X11rbPointerObserver::connect().unwrap();

    // Exercise
    connection.warp_pointer(NONE, root, 0, 0, 0, 0, 350, 220).unwrap();
    connection.xtest_fake_input(BUTTON_PRESS_EVENT, RIGHT_BUTTON, CURRENT_TIME, root, 0, 0, 0).unwrap();
    // A round trip: the server has handled the requests before it answers.
    connection.get_input_focus().unwrap().reply().unwrap();
    let pointer_snapshot = pointer_observer.pointer();
    // Released at once, so that the next test starts with the button up.
    connection.xtest_fake_input(BUTTON_RELEASE_EVENT, RIGHT_BUTTON, CURRENT_TIME, root, 0, 0, 0).unwrap();
    connection.get_input_focus().unwrap().reply().unwrap();

    // Verify
    assert_eq!(
        pointer_snapshot,
        Ok(PointerSnapshot {
            position: PixelPoint { x: 350.0, y: 220.0 },
            primary_button_down: false,
            other_button_down: true,
            press_counts: None
        })
    );
}
