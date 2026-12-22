//! Tests against the Windows display, which only an interactive session has,
//! as GitHub's Windows runners do: not the session of the services.
//! `scripts/display-tests.sh` runs them, one at a time, since they move the
//! pointer and press its buttons.
#![cfg(target_os = "windows")]

use std::ffi::OsString;
use std::os::windows::ffi::OsStrExt;
use std::time::{Duration, Instant};

use cyrano_ai_support_session::{PixelPoint, PointerObserver, PointerSnapshot, PressCounts, RequirementError};
use cyrano_win32_pointer_observer::Win32PointerObserver;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, HWND, LocalFree, WAIT_OBJECT_0};
use windows_sys::Win32::Graphics::Gdi::{CreateSolidBrush, UpdateWindow};
use windows_sys::Win32::Security::Authorization::ConvertStringSidToSidW;
use windows_sys::Win32::Security::{
    DuplicateTokenEx, GetLengthSid, GetSidSubAuthority, GetSidSubAuthorityCount, GetTokenInformation,
    SID_AND_ATTRIBUTES, SecurityImpersonation, SetTokenInformation, TOKEN_ADJUST_DEFAULT, TOKEN_ASSIGN_PRIMARY,
    TOKEN_DUPLICATE, TOKEN_MANDATORY_LABEL, TOKEN_QUERY, TokenIntegrityLevel, TokenPrimary,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::SystemServices::SE_GROUP_INTEGRITY;
use windows_sys::Win32::System::Threading::{
    CREATE_UNICODE_ENVIRONMENT, CreateProcessAsUserW, GetCurrentProcess, GetExitCodeProcess, OpenProcessToken,
    PROCESS_INFORMATION, STARTUPINFOW, WaitForSingleObject,
};
use windows_sys::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_MOUSE, MOUSE_EVENT_FLAGS, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MIDDLEDOWN,
    MOUSEEVENTF_MIDDLEUP, MOUSEINPUT, SendInput,
};
use windows_sys::Win32::UI::Input::{RAWINPUTDEVICE, RAWINPUTDEVICE_FLAGS, RIDEV_REMOVE, RegisterRawInputDevices};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetForegroundWindow, HWND_MESSAGE, MSG,
    PM_REMOVE, PeekMessageW, RegisterClassW, SetCursorPos, TranslateMessage, WNDCLASSW, WS_EX_TOPMOST, WS_POPUP,
    WS_VISIBLE,
};

/// How long a sent input may take to reach the pointer's state.
const INPUT_DELIVERY_TIMEOUT: Duration = Duration::from_secs(2);
/// How long the process that polls from another integrity level may take.
const POLLING_PROCESS_TIMEOUT: Duration = Duration::from_secs(30);
/// Set in the process that a test starts from its own executable to poll the
/// pointer once, at another integrity level.
const POLLING_PROCESS_VARIABLE: &str = "CYRANO_POLLING_PROCESS";
/// The exit codes of that process: its poll failed, or succeeded.
const POLL_FAILED: u32 = 3;
const POLL_SUCCEEDED: u32 = 4;
/// One integrity level below another: medium (0x2000) below high (0x3000).
const ONE_INTEGRITY_LEVEL: u32 = 0x1000;

/// Moves the pointer to `(x, y)`, in the primary display's pixels.
fn move_pointer(x: i32, y: i32) {
    // SAFETY: plain calls; the thread counts in the displays' own pixels.
    unsafe {
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        assert_ne!(SetCursorPos(x, y), 0, "the pointer did not move: {}", std::io::Error::last_os_error());
    }
}

/// Sends the mouse's button event `flags` where the pointer is, as the
/// mouse itself would.
fn send_button_event(flags: MOUSE_EVENT_FLAGS) {
    let input = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 { mi: MOUSEINPUT { dwFlags: flags, ..MOUSEINPUT::default() } },
    };
    // SAFETY: one input of the size that it says.
    let sent = unsafe { SendInput(1, &input, size_of::<INPUT>() as i32) };
    assert_eq!(sent, 1, "the input was not sent: {}", std::io::Error::last_os_error());
}

/// Sends the mouse's button events `flags`, in this order and at once, as a
/// touchpad's tap does, where the pointer is.
fn send_button_events_at_once(flags: &[MOUSE_EVENT_FLAGS]) {
    let inputs: Vec<INPUT> = flags
        .iter()
        .map(|&flags| INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 { mi: MOUSEINPUT { dwFlags: flags, ..MOUSEINPUT::default() } },
        })
        .collect();
    // SAFETY: inputs of the size that they say.
    let sent = unsafe { SendInput(inputs.len() as u32, inputs.as_ptr(), size_of::<INPUT>() as i32) };
    assert_eq!(sent as usize, inputs.len(), "the inputs were not sent: {}", std::io::Error::last_os_error());
}

/// Where the pointer is, and whether its primary and other buttons are
/// down, as a snapshot says, without its press counts.
#[derive(Clone, Copy, Debug, PartialEq)]
struct PointerState {
    position: PixelPoint,
    primary_button_down: bool,
    other_button_down: bool,
}

impl PointerState {
    fn of(pointer_snapshot: PointerSnapshot) -> PointerState {
        PointerState {
            position: pointer_snapshot.position,
            primary_button_down: pointer_snapshot.primary_button_down,
            other_button_down: pointer_snapshot.other_button_down,
        }
    }
}

/// The pointer's state once it is `expected`, or as it is when the sent
/// input has had time enough to arrive: Windows delivers it asynchronously.
fn pointer_once(
    pointer_observer: &Win32PointerObserver,
    expected: PointerState,
) -> Result<PointerState, RequirementError> {
    let deadline = Instant::now() + INPUT_DELIVERY_TIMEOUT;
    loop {
        let pointer_state = pointer_observer.pointer().map(PointerState::of);
        if pointer_state.as_ref() == Ok(&expected) || Instant::now() >= deadline {
            return pointer_state;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// The press counts of a poll, which the observer always gives.
fn press_counts(pointer_observer: &Win32PointerObserver) -> PressCounts {
    pointer_observer.pointer().unwrap().press_counts.unwrap()
}

#[test]
#[ignore = "needs the Windows display of an interactive session: scripts/display-tests.sh runs it"]
fn a_pressed_left_button_is_seen_down_where_the_pointer_is() {
    // Setup SUT
    let pointer_observer = Win32PointerObserver::start().unwrap();

    // Exercise
    move_pointer(300, 200);
    send_button_event(MOUSEEVENTF_LEFTDOWN);
    let expected = PointerState {
        position: PixelPoint { x: 300.0, y: 200.0 },
        primary_button_down: true,
        other_button_down: false,
    };
    let pointer_snapshot = pointer_once(&pointer_observer, expected);
    // Released at once, so that the next test starts with the button up.
    send_button_event(MOUSEEVENTF_LEFTUP);

    // Verify
    assert_eq!(pointer_snapshot, Ok(expected));
}

#[test]
#[ignore = "needs the Windows display of an interactive session: scripts/display-tests.sh runs it"]
fn a_released_left_button_is_seen_up_where_the_pointer_is() {
    // Setup SUT
    let pointer_observer = Win32PointerObserver::start().unwrap();
    move_pointer(400, 250);
    send_button_event(MOUSEEVENTF_LEFTDOWN);
    let position = PixelPoint { x: 400.0, y: 250.0 };
    let pressed = PointerState { position, primary_button_down: true, other_button_down: false };
    let pressed_snapshot = pointer_once(&pointer_observer, pressed);

    // Exercise
    send_button_event(MOUSEEVENTF_LEFTUP);
    let released = PointerState { position, primary_button_down: false, other_button_down: false };
    let released_snapshot = pointer_once(&pointer_observer, released);

    // Verify
    // Seen down first: else up proves nothing, as the button starts up.
    assert_eq!([pressed_snapshot, released_snapshot], [Ok(pressed), Ok(released)]);
}

#[test]
#[ignore = "needs the Windows display of an interactive session: scripts/display-tests.sh runs it"]
fn a_press_and_release_between_two_polls_count_one_press_of_the_primary_button() {
    // Setup SUT
    let pointer_observer = Win32PointerObserver::start().unwrap();
    move_pointer(320, 240);
    let press_counts_before = press_counts(&pointer_observer);

    // Exercise
    send_button_events_at_once(&[MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP]);
    // Both events reach the system well before the next poll.
    std::thread::sleep(Duration::from_millis(200));
    let press_counts_after = press_counts(&pointer_observer);

    // Verify
    assert_eq!(
        press_counts_after,
        PressCounts { primary: press_counts_before.primary.wrapping_add(1), other: press_counts_before.other }
    );
}

#[test]
#[ignore = "needs the Windows display of an interactive session: scripts/display-tests.sh runs it"]
fn a_tap_is_counted_by_an_observer_after_another_has_started() {
    // Setup SUT
    let pointer_observer = Win32PointerObserver::start().unwrap();
    let _replacing_pointer_observer = Win32PointerObserver::start().unwrap();
    move_pointer(340, 260);
    let press_counts_before = press_counts(&pointer_observer);

    // Exercise
    send_button_events_at_once(&[MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP]);
    // Both events reach the system well before the next poll.
    std::thread::sleep(Duration::from_millis(200));
    let press_counts_after = press_counts(&pointer_observer);

    // Verify
    assert_eq!(
        press_counts_after,
        PressCounts { primary: press_counts_before.primary.wrapping_add(1), other: press_counts_before.other }
    );
}

#[test]
#[ignore = "needs the Windows display of an interactive session: scripts/display-tests.sh runs it"]
fn a_tap_is_counted_after_another_window_of_the_process_took_the_raw_input_and_its_registration_was_removed() {
    // Setup SUT
    let pointer_observer = Win32PointerObserver::start().unwrap();
    let other_window = MessageOnlyWindow::open();
    register_mouse_raw_input(other_window.window, 0);
    register_mouse_raw_input(std::ptr::null_mut(), RIDEV_REMOVE);
    move_pointer(360, 280);
    let press_counts_before = press_counts(&pointer_observer);
    // The observer registers again on its thread, after its poll.
    std::thread::sleep(Duration::from_millis(200));

    // Exercise
    send_button_events_at_once(&[MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP]);
    // Both events reach the system well before the next poll.
    std::thread::sleep(Duration::from_millis(200));
    let press_counts_after = press_counts(&pointer_observer);

    // Verify
    assert_eq!(
        press_counts_after,
        PressCounts { primary: press_counts_before.primary.wrapping_add(1), other: press_counts_before.other }
    );
}

/// Registers `window` for the mouse's raw input with `flags`, as another
/// part of the process may, such as winit's event loop.
fn register_mouse_raw_input(window: HWND, flags: RAWINPUTDEVICE_FLAGS) {
    let mouse = RAWINPUTDEVICE { usUsagePage: 0x01, usUsage: 0x02, dwFlags: flags, hwndTarget: window };
    // SAFETY: one device, of the size given.
    let registered = unsafe { RegisterRawInputDevices(&mouse, 1, size_of::<RAWINPUTDEVICE>() as u32) };
    assert_ne!(registered, 0, "the raw input was not registered: {}", std::io::Error::last_os_error());
}

/// A message-only window of this thread, until dropped.
struct MessageOnlyWindow {
    window: HWND,
}

impl MessageOnlyWindow {
    fn open() -> MessageOnlyWindow {
        let class_name = wide("CyranoTestMessageOnlyWindow");
        // SAFETY: the class's strings outlive the window, which is destroyed
        // when this is dropped.
        let window = unsafe {
            let instance = GetModuleHandleW(std::ptr::null());
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: Some(DefWindowProcW),
                hInstance: instance,
                lpszClassName: class_name.as_ptr(),
                ..WNDCLASSW::default()
            });
            CreateWindowExW(
                0,
                class_name.as_ptr(),
                std::ptr::null(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                std::ptr::null_mut(),
                instance,
                std::ptr::null(),
            )
        };
        assert!(!window.is_null(), "the window was not made: {}", std::io::Error::last_os_error());
        MessageOnlyWindow { window }
    }
}

impl Drop for MessageOnlyWindow {
    fn drop(&mut self) {
        // SAFETY: the window that this made, on this thread.
        unsafe { DestroyWindow(self.window) };
    }
}

// The middle button stands for every button but the left: a right press
// would open a context menu under the pointer, which would stay open over
// the screen of the tests that follow.
#[test]
#[ignore = "needs the Windows display of an interactive session: scripts/display-tests.sh runs it"]
fn a_pressed_middle_button_is_seen_as_another_button_down_where_the_pointer_is() {
    // Setup SUT
    let pointer_observer = Win32PointerObserver::start().unwrap();

    // Exercise
    move_pointer(350, 220);
    send_button_event(MOUSEEVENTF_MIDDLEDOWN);
    let expected = PointerState {
        position: PixelPoint { x: 350.0, y: 220.0 },
        primary_button_down: false,
        other_button_down: true,
    };
    let pointer_snapshot = pointer_once(&pointer_observer, expected);
    // Released at once, so that the next test starts with the button up.
    send_button_event(MOUSEEVENTF_MIDDLEUP);

    // Verify
    assert_eq!(pointer_snapshot, Ok(expected));
}

/// `text` as a NUL-terminated UTF-16 string.
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// Handles the messages that wait for this thread's windows.
fn pump_messages() {
    let mut message = MSG::default();
    // SAFETY: a message structure that the loop owns.
    unsafe {
        while PeekMessageW(&mut message, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}

/// A window of this process in front of every other, brought there by a
/// click on it, as the user brings a program to the front. It closes when
/// dropped.
struct FrontWindow {
    window: HWND,
}

impl FrontWindow {
    fn open() -> FrontWindow {
        let class_name = wide("CyranoFrontWindow");
        // SAFETY: the class's strings live until the window is made, and the
        // window lives until the value is dropped.
        let window = unsafe {
            SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let instance = GetModuleHandleW(std::ptr::null());
            let window_class = WNDCLASSW {
                lpfnWndProc: Some(DefWindowProcW),
                hInstance: instance,
                hbrBackground: CreateSolidBrush(0x00FF_FFFF),
                lpszClassName: class_name.as_ptr(),
                ..WNDCLASSW::default()
            };
            // A class stays registered until the process ends.
            RegisterClassW(&window_class);
            let window = CreateWindowExW(
                WS_EX_TOPMOST,
                class_name.as_ptr(),
                class_name.as_ptr(),
                WS_POPUP | WS_VISIBLE,
                100,
                100,
                400,
                300,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                instance,
                std::ptr::null(),
            );
            assert!(!window.is_null(), "no window: {}", std::io::Error::last_os_error());
            UpdateWindow(window);
            window
        };
        pump_messages();
        move_pointer(300, 250);
        send_button_event(MOUSEEVENTF_LEFTDOWN);
        send_button_event(MOUSEEVENTF_LEFTUP);
        let deadline = Instant::now() + INPUT_DELIVERY_TIMEOUT;
        // SAFETY: a plain query.
        while unsafe { GetForegroundWindow() } != window && Instant::now() < deadline {
            pump_messages();
            std::thread::sleep(Duration::from_millis(20));
        }
        // SAFETY: a plain query.
        assert_eq!(unsafe { GetForegroundWindow() }, window, "the window did not come to the front");
        FrontWindow { window }
    }
}

impl Drop for FrontWindow {
    fn drop(&mut self) {
        // SAFETY: the window that this thread made.
        unsafe { DestroyWindow(self.window) };
        pump_messages();
    }
}

/// In the process that `poll_from_a_lower_integrity_level` starts: polls the
/// pointer once, and ends with the poll's outcome. In any other, nothing.
fn poll_and_end_in_the_polling_process() {
    if std::env::var_os(POLLING_PROCESS_VARIABLE).is_some() {
        let exit_code =
            if Win32PointerObserver::start().unwrap().pointer().is_ok() { POLL_SUCCEEDED } else { POLL_FAILED };
        std::process::exit(exit_code as i32);
    }
}

/// The integrity level of this process's token.
fn own_integrity_level(token: HANDLE) -> u32 {
    let mut label_buffer = [0u64; 16];
    let mut label_size = 0;
    // SAFETY: a buffer aligned for the label, and large enough for its SID.
    unsafe {
        let read = GetTokenInformation(
            token,
            TokenIntegrityLevel,
            label_buffer.as_mut_ptr().cast(),
            size_of_val(&label_buffer) as u32,
            &mut label_size,
        );
        assert_ne!(read, 0, "the integrity level: {}", std::io::Error::last_os_error());
        let label_sid = (*label_buffer.as_ptr().cast::<TOKEN_MANDATORY_LABEL>()).Label.Sid;
        *GetSidSubAuthority(label_sid, u32::from(*GetSidSubAuthorityCount(label_sid)) - 1)
    }
}

/// The exit code of `test_name` run alone from this test's executable, in a
/// process `levels_below` integrity levels below this one, which polls once.
fn poll_from_a_lower_integrity_level(test_name: &str, levels_below: u32) -> u32 {
    let executable = std::env::current_exe().unwrap();
    let mut command_line = wide(&format!("\"{}\" --exact {test_name} --ignored", executable.display()));
    let mut environment: Vec<u16> = Vec::new();
    for (name, value) in std::env::vars_os().chain([(POLLING_PROCESS_VARIABLE.into(), OsString::from("1"))]) {
        environment.extend(name.encode_wide().chain([u16::from(b'=')]).chain(value.encode_wide()).chain([0]));
    }
    environment.push(0);
    // SAFETY: tokens, a SID and process handles that are freed once used,
    // and strings and structures that outlive the calls.
    unsafe {
        let mut own_token = std::ptr::null_mut();
        let access = TOKEN_DUPLICATE | TOKEN_QUERY | TOKEN_ADJUST_DEFAULT | TOKEN_ASSIGN_PRIMARY;
        assert_ne!(OpenProcessToken(GetCurrentProcess(), access, &mut own_token), 0);
        let integrity_level = own_integrity_level(own_token) - levels_below * ONE_INTEGRITY_LEVEL;
        let mut polling_token = std::ptr::null_mut();
        let duplicated =
            DuplicateTokenEx(own_token, 0, std::ptr::null(), SecurityImpersonation, TokenPrimary, &mut polling_token);
        assert_ne!(duplicated, 0, "the token: {}", std::io::Error::last_os_error());
        CloseHandle(own_token);
        let mut integrity_sid = std::ptr::null_mut();
        assert_ne!(ConvertStringSidToSidW(wide(&format!("S-1-16-{integrity_level}")).as_ptr(), &mut integrity_sid), 0);
        let label = TOKEN_MANDATORY_LABEL {
            Label: SID_AND_ATTRIBUTES { Sid: integrity_sid, Attributes: SE_GROUP_INTEGRITY as u32 },
        };
        let label_size = size_of::<TOKEN_MANDATORY_LABEL>() as u32 + GetLengthSid(integrity_sid);
        let lowered = SetTokenInformation(polling_token, TokenIntegrityLevel, (&raw const label).cast(), label_size);
        assert_ne!(lowered, 0, "the integrity level: {}", std::io::Error::last_os_error());
        LocalFree(integrity_sid);
        let startup_info = STARTUPINFOW { cb: size_of::<STARTUPINFOW>() as u32, ..STARTUPINFOW::default() };
        let mut process_information = PROCESS_INFORMATION::default();
        let started = CreateProcessAsUserW(
            polling_token,
            std::ptr::null(),
            command_line.as_mut_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            0,
            CREATE_UNICODE_ENVIRONMENT,
            environment.as_ptr().cast(),
            std::ptr::null(),
            &startup_info,
            &mut process_information,
        );
        assert_ne!(started, 0, "the polling process: {}", std::io::Error::last_os_error());
        CloseHandle(polling_token);
        let waited = WaitForSingleObject(process_information.hProcess, POLLING_PROCESS_TIMEOUT.as_millis() as u32);
        assert_eq!(waited, WAIT_OBJECT_0, "the polling process did not end");
        let mut exit_code = 0;
        GetExitCodeProcess(process_information.hProcess, &mut exit_code);
        CloseHandle(process_information.hProcess);
        CloseHandle(process_information.hThread);
        exit_code
    }
}

#[test]
#[ignore = "needs the Windows display of an interactive session: scripts/display-tests.sh runs it"]
fn a_poll_while_a_window_of_a_higher_integrity_level_is_in_front_fails() {
    // In the polling process: the poll alone
    poll_and_end_in_the_polling_process();

    // Setup SUT
    let front_window = FrontWindow::open();

    // Exercise
    let poll_exit_code =
        poll_from_a_lower_integrity_level("a_poll_while_a_window_of_a_higher_integrity_level_is_in_front_fails", 1);
    drop(front_window);

    // Verify
    assert_eq!(poll_exit_code, POLL_FAILED);
}

#[test]
#[ignore = "needs the Windows display of an interactive session: scripts/display-tests.sh runs it"]
fn a_poll_while_a_window_of_the_same_integrity_level_is_in_front_succeeds() {
    // In the polling process: the poll alone
    poll_and_end_in_the_polling_process();

    // Setup SUT
    let front_window = FrontWindow::open();

    // Exercise
    let poll_exit_code =
        poll_from_a_lower_integrity_level("a_poll_while_a_window_of_the_same_integrity_level_is_in_front_succeeds", 0);
    drop(front_window);

    // Verify
    assert_eq!(poll_exit_code, POLL_SUCCEEDED);
}
