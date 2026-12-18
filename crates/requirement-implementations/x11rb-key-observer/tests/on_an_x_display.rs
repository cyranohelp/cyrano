//! Tests against the X display of `DISPLAY`. `scripts/display-tests.sh` runs
//! them under Xvfb, one at a time, since they press its keys.
#![cfg(target_os = "linux")]

use std::time::{Duration, Instant};

use cyrano_ai_support_session::KeyObserver;
use cyrano_x11rb_key_observer::X11rbKeyObserver;
use x11rb::CURRENT_TIME;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{ConnectionExt as _, KEY_PRESS_EVENT, KEY_RELEASE_EVENT};
use x11rb::protocol::xtest::ConnectionExt as _;

/// How long the observer's thread may take to read an event.
const PATIENCE: Duration = Duration::from_secs(5);

/// What `key_observer` tells once it has seen a key pressed, or after `PATIENCE`.
fn since_last_key_press_once_seen(key_observer: &X11rbKeyObserver) -> Option<Duration> {
    let deadline = Instant::now() + PATIENCE;
    loop {
        let since_last_key_press = key_observer.since_last_key_press().unwrap();
        if since_last_key_press.is_some() || Instant::now() >= deadline {
            return since_last_key_press;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
#[ignore = "needs an X display: scripts/display-tests.sh runs it under Xvfb"]
fn a_key_pressed_anywhere_is_seen_as_pressed_just_now() {
    // Setup SUT
    let (connection, screen_number) = x11rb::connect(None).unwrap();
    let root = connection.setup().roots[screen_number].root;
    let keycode = connection.setup().min_keycode + 30;
    let key_observer = X11rbKeyObserver::connect().unwrap();

    // Exercise
    connection.xtest_fake_input(KEY_PRESS_EVENT, keycode, CURRENT_TIME, root, 0, 0, 0).unwrap();
    connection.xtest_fake_input(KEY_RELEASE_EVENT, keycode, CURRENT_TIME, root, 0, 0, 0).unwrap();
    // A round trip: the server has handled the requests before it answers.
    connection.get_input_focus().unwrap().reply().unwrap();
    let since_last_key_press = since_last_key_press_once_seen(&key_observer);

    // Verify
    assert!(since_last_key_press.is_some_and(|since_last_key_press| since_last_key_press < PATIENCE));
}

#[test]
#[ignore = "needs an X display: scripts/display-tests.sh runs it under Xvfb"]
fn without_a_key_pressed_since_it_connected_the_observer_tells_none() {
    // Setup SUT
    let key_observer = X11rbKeyObserver::connect().unwrap();

    // Exercise and verify
    assert_eq!(key_observer.since_last_key_press().unwrap(), None);
}
