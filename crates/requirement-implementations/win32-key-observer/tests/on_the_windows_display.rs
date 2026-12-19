//! Tests against the Windows display, which only an interactive session has,
//! as GitHub's Windows runners do: not the session of the services.
//! `scripts/display-tests.sh` runs them, one at a time, since they press
//! keys.
#![cfg(target_os = "windows")]

use std::time::{Duration, Instant};

use cyrano_ai_support_session::KeyObserver;
use cyrano_win32_key_observer::Win32KeyObserver;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput, VK_SHIFT,
};

/// How long a sent input may take to reach the observer.
const INPUT_DELIVERY_TIMEOUT: Duration = Duration::from_secs(2);

/// Sends Shift's `flags`, as the keyboard itself would: Shift alone types
/// nothing into whatever window is in front.
fn send_shift_event(flags: KEYBD_EVENT_FLAGS) {
    let input = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VK_SHIFT, dwFlags: flags, ..KEYBDINPUT::default() } },
    };
    // SAFETY: one input of the size that it says.
    let sent = unsafe { SendInput(1, &input, size_of::<INPUT>() as i32) };
    assert_eq!(sent, 1, "the input was not sent: {}", std::io::Error::last_os_error());
}

#[test]
#[ignore = "needs the Windows display of an interactive session: scripts/display-tests.sh runs it"]
fn a_key_pressed_after_the_observer_started_is_seen_as_just_pressed() {
    // Setup SUT
    let key_observer = Win32KeyObserver::start().unwrap();

    // Exercise
    send_shift_event(0);
    send_shift_event(KEYEVENTF_KEYUP);
    let deadline = Instant::now() + INPUT_DELIVERY_TIMEOUT;
    let mut since_last_key_press = key_observer.since_last_key_press();
    while since_last_key_press == Ok(None) && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
        since_last_key_press = key_observer.since_last_key_press();
    }

    // Verify
    assert!(
        since_last_key_press.as_ref().is_ok_and(|since| since.is_some_and(|since| since < INPUT_DELIVERY_TIMEOUT)),
        "{since_last_key_press:?}"
    );
}
