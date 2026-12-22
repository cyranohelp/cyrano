//! Tests of the overlay and the panel against the Windows display, with the
//! user interface's own windows: each test runs `run_user_interface`,
//! publishes a phase as `AiSupportSession` would, and looks at where the
//! clicks go, which window is active, and what the screen capturer captures.
//! A window of the test, white and as large as the primary display, stands
//! for the application the user works in. `scripts/display-tests.sh` runs
//! them in an interactive session, each in a process of its own, since winit
//! makes one event loop per process. They check the display at the scale
//! that the session has.
#![cfg(target_os = "windows")]

use std::collections::{HashSet, VecDeque};
use std::sync::atomic::{AtomicIsize, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use cyrano_ai_support_session::{
    ClickStep, Command, Helper, HelperVoice, Language, ManualStep, Phase, PixelRect, PublishedState,
    RemoteSupportSessionPhase, Request, ScreenCapturer, Screenshot, State, Voice,
};
use cyrano_gdi_screen_capturer::GdiScreenCapturer;
use cyrano_ui::{ShortcutMode, UserInterfaceConfiguration, run_user_interface};
use global_hotkey::hotkey::{Code, HotKey};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    GetMonitorInfoW, GetStockObject, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint, WHITE_BRUSH,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYEVENTF_KEYUP, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP,
    MOUSEINPUT, SendInput, VIRTUAL_KEY, VK_ESCAPE,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, EnumWindows, FindWindowExW, GW_HWNDNEXT, GetForegroundWindow,
    GetMenuItemCount, GetMessageW, GetWindow, GetWindowRect, GetWindowTextLengthW, GetWindowThreadProcessId, HMENU,
    HWND_NOTOPMOST, IsWindowVisible, MN_GETHMENU, MSG, PostMessageW, RegisterClassW, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, SendMessageW, SetCursorPos, SetForegroundWindow, SetWindowPos, TranslateMessage, WA_INACTIVE,
    WM_ACTIVATE, WM_KILLFOCUS, WM_LBUTTONDOWN, WM_LBUTTONUP, WNDCLASSW, WS_EX_TOPMOST, WS_POPUP, WS_VISIBLE,
};
use windows_sys::core::BOOL;

/// The class of the windows that show menus, Windows's own.
const MENU_WINDOW_CLASS: &str = "#32768";
/// How long the user interface may take to show its overlay, and the panel
/// to settle.
const START_TIMEOUT: Duration = Duration::from_secs(30);
/// How long the panel waits without moving before it counts as settled: its
/// moves take a second.
const SETTLING_TIME: Duration = Duration::from_millis(1500);
/// How long a click may take to reach the user interface or the window of
/// the test.
const CLICK_DELIVERY_TIMEOUT: Duration = Duration::from_secs(2);
/// How long after a click down the panel the next one follows, unless a
/// command arrives first: most of them miss the button, and waiting
/// `CLICK_DELIVERY_TIMEOUT` for each took most of a test's time.
const CLICK_INTERVAL: Duration = Duration::from_millis(250);
/// How far a channel of a pixel may stray from the colour expected: the
/// overlay's blending rounds.
const CHANNEL_TOLERANCE: i32 = 6;

#[test]
#[ignore = "needs a display: scripts/display-tests.sh runs it"]
fn at_a_step_the_overlay_covers_the_primary_display_but_its_last_row_without_taking_focus() {
    // Setup SUT
    let window_beneath = WindowBeneath::in_front();
    let user_interface = UserInterface::start(UserInterfaceConfiguration {
        shortcut: HotKey::new(None, Code::F9),
        shortcut_mode: ShortcutMode::PressTwice,
        language: Language::English,
    });

    // Exercise
    user_interface.show_settled(Phase::ManualStep {
        number: 1,
        step: ManualStep {
            instruction: "Open the printer's tray".to_string(),
            detail: None,
            recovery: false,
            completes_request: false,
            caution_level: None,
        },
    });

    // Verify
    let display = primary_display_rect();
    let display_but_its_last_row = (display.left, display.top, display.right, display.bottom - 1);
    assert_eq!(edges(window_rect(user_interface.overlay_window)), display_but_its_last_row);
    assert_eq!(foreground_window(), window_beneath.window());
    assert_eq!(window_beneath.deactivations(), 0);
}

#[test]
#[ignore = "needs a display: scripts/display-tests.sh runs it"]
fn at_a_step_the_overlay_is_above_the_taskbar_while_the_window_beneath_stays_in_front() {
    // Setup SUT
    let window_beneath = WindowBeneath::in_front();
    let user_interface = UserInterface::start(UserInterfaceConfiguration {
        shortcut: HotKey::new(None, Code::F9),
        shortcut_mode: ShortcutMode::PressTwice,
        language: Language::English,
    });
    let taskbar_window = windows_of_class("Shell_TrayWnd").into_iter().next().expect("the taskbar has a window");

    // Exercise
    user_interface.show_settled(Phase::ManualStep {
        number: 1,
        step: ManualStep {
            instruction: "Open the printer's tray".to_string(),
            detail: None,
            recovery: false,
            completes_request: false,
            caution_level: None,
        },
    });

    // Verify
    assert_eq!(foreground_window(), window_beneath.window());
    assert!(stacked_above(user_interface.overlay_window, taskbar_window), "the taskbar is above the overlay");
}

#[test]
#[ignore = "needs a display: scripts/display-tests.sh runs it"]
fn after_the_taskbar_comes_to_the_front_the_overlay_stays_above_it() {
    // Setup SUT
    let _window_beneath = WindowBeneath::in_front();
    let user_interface = UserInterface::start(UserInterfaceConfiguration {
        shortcut: HotKey::new(None, Code::F9),
        shortcut_mode: ShortcutMode::PressTwice,
        language: Language::English,
    });
    user_interface.show_settled(Phase::ManualStep {
        number: 1,
        step: ManualStep {
            instruction: "Open the printer's tray".to_string(),
            detail: None,
            recovery: false,
            completes_request: false,
            caution_level: None,
        },
    });
    let taskbar_window = windows_of_class("Shell_TrayWnd").into_iter().next().expect("the taskbar has a window");

    // Exercise
    // The process of the window in front may bring another window to the
    // front, as a click on the taskbar would.
    // SAFETY: a plain request about the taskbar's window.
    unsafe { SetForegroundWindow(taskbar_window) };
    thread::sleep(SETTLING_TIME);

    // Verify
    assert_eq!(foreground_window(), taskbar_window);
    assert!(stacked_above(user_interface.overlay_window, taskbar_window), "the taskbar is above the overlay");
}

#[test]
#[ignore = "needs a display: scripts/display-tests.sh runs it"]
fn after_the_tray_menu_opened_and_closed_the_overlay_covers_the_primary_display_at_a_step() {
    // Setup SUT
    let _window_beneath = WindowBeneath::in_front();
    let user_interface = UserInterface::start(UserInterfaceConfiguration {
        shortcut: HotKey::new(None, Code::F9),
        shortcut_mode: ShortcutMode::PressTwice,
        language: Language::English,
    });
    open_tray_menu();
    close_tray_menu();

    // Exercise
    user_interface.show_settled(Phase::ManualStep {
        number: 1,
        step: ManualStep {
            instruction: "Open the printer's tray".to_string(),
            detail: None,
            recovery: false,
            completes_request: false,
            caution_level: None,
        },
    });

    // Verify
    let display = primary_display_rect();
    let display_but_its_last_row = (display.left, display.top, display.right, display.bottom - 1);
    assert_eq!(edges(window_rect(user_interface.overlay_window)), display_but_its_last_row);
}

#[test]
#[ignore = "needs a display: scripts/display-tests.sh runs it"]
fn an_update_that_comes_while_the_tray_menu_is_open_shows_in_the_menu_once_it_opens_again() {
    // Setup SUT
    let _window_beneath = WindowBeneath::in_front();
    let user_interface = UserInterface::start(UserInterfaceConfiguration {
        shortcut: HotKey::new(None, Code::F9),
        shortcut_mode: ShortcutMode::PressTwice,
        language: Language::English,
    });
    open_tray_menu();

    // Exercise
    user_interface.published_state.publish(State { phase: Phase::Idle, voice: Voice::Silent, update_waiting: true });
    thread::sleep(SETTLING_TIME);
    close_tray_menu();
    let item_count = menu_item_count(open_tray_menu());
    close_tray_menu();

    // Verify
    // Ask for help, a separator, install the update, the settings and quit.
    assert_eq!(item_count, 5);
}

#[test]
#[ignore = "needs a display: scripts/display-tests.sh runs it"]
fn a_click_on_the_overlay_at_a_click_step_reaches_the_window_beneath_which_stays_active() {
    // Setup SUT
    let window_beneath = WindowBeneath::in_front();
    let user_interface = UserInterface::start(UserInterfaceConfiguration {
        shortcut: HotKey::new(None, Code::F9),
        shortcut_mode: ShortcutMode::PressTwice,
        language: Language::English,
    });
    let display = primary_display_rect();
    let target = PixelRect { x: 40.0, y: 40.0, width: 120.0, height: 50.0 };
    user_interface.show_settled(Phase::ClickStep {
        number: 1,
        step: ClickStep {
            instruction: "Click the button".to_string(),
            detail: None,
            target,
            recovery: false,
            completes_request: false,
            caution_level: None,
        },
        ends_with_next_button: false,
    });
    let clicks_before = window_beneath.clicks();

    // Exercise
    click(display.left + 100, display.top + 65);

    // Verify
    assert!(window_beneath.clicked_since(clicks_before), "the click did not reach the window beneath");
    assert_eq!(user_interface.next_command_but_the_panel_area(CLICK_DELIVERY_TIMEOUT), None);
    assert_eq!(foreground_window(), window_beneath.window());
    assert_eq!(window_beneath.deactivations(), 0);
}

#[test]
#[ignore = "needs a display: scripts/display-tests.sh runs it"]
fn a_click_on_the_dimmed_overlay_while_looking_tells_to_wait_and_reaches_no_window_beneath() {
    // Setup SUT
    let window_beneath = WindowBeneath::in_front();
    let user_interface = UserInterface::start(UserInterfaceConfiguration {
        shortcut: HotKey::new(None, Code::F9),
        shortcut_mode: ShortcutMode::PressTwice,
        language: Language::English,
    });
    let display = primary_display_rect();
    let panel_area = user_interface
        .show_settled(Phase::Looking { request: Request::parse("Scan a document").unwrap(), told_to_wait: false });
    let clicks_before = window_beneath.clicks();

    // Exercise
    let (x, y) = corner_outside(panel_area);
    click(display.left + x, display.top + y);

    // Verify
    assert_eq!(user_interface.next_command_but_the_panel_area(CLICK_DELIVERY_TIMEOUT), Some(Command::ClickDuringLook));
    assert_eq!(window_beneath.clicks(), clicks_before);
    assert_eq!(foreground_window(), window_beneath.window());
    assert_eq!(window_beneath.deactivations(), 0);
}

#[test]
#[ignore = "needs a display: scripts/display-tests.sh runs it"]
fn a_click_on_the_panels_next_button_says_the_step_is_done_and_the_window_beneath_stays_active() {
    // Setup SUT
    let window_beneath = WindowBeneath::in_front();
    let user_interface = UserInterface::start(UserInterfaceConfiguration {
        shortcut: HotKey::new(None, Code::F9),
        shortcut_mode: ShortcutMode::PressTwice,
        language: Language::English,
    });
    let panel_area = user_interface.show_settled(Phase::ManualStep {
        number: 1,
        step: ManualStep {
            instruction: "Open the printer's tray".to_string(),
            detail: None,
            recovery: false,
            completes_request: false,
            caution_level: None,
        },
    });
    let clicks_before = window_beneath.clicks();

    // Exercise
    let next_command = user_interface.click_down_the_middle_until(panel_area, &Command::Next);

    // Verify
    assert_eq!(next_command, Some(Command::Next));
    assert_eq!(window_beneath.clicks(), clicks_before);
    assert_eq!(foreground_window(), window_beneath.window());
    assert_eq!(window_beneath.deactivations(), 0);
}

#[test]
#[ignore = "needs a display: scripts/display-tests.sh runs it"]
fn the_panel_area_that_the_user_interface_tells_is_where_the_panels_window_is() {
    // Setup SUT
    let _window_beneath = WindowBeneath::in_front();
    let user_interface = UserInterface::start(UserInterfaceConfiguration {
        shortcut: HotKey::new(None, Code::F9),
        shortcut_mode: ShortcutMode::PressTwice,
        language: Language::English,
    });

    // Exercise
    let panel_area = user_interface.show_settled(Phase::ManualStep {
        number: 1,
        step: ManualStep {
            instruction: "Open the printer's tray".to_string(),
            detail: None,
            recovery: false,
            completes_request: false,
            caution_level: None,
        },
    });

    // Verify
    let display = primary_display_rect();
    let panel_window = user_interface.panel_window().expect("the panel has no window");
    let panel_rect = window_rect(panel_window);
    let told = [panel_area.x, panel_area.y, panel_area.x + panel_area.width, panel_area.y + panel_area.height];
    let actual = [
        panel_rect.left - display.left,
        panel_rect.top - display.top,
        panel_rect.right - display.left,
        panel_rect.bottom - display.top,
    ];
    for (told_edge, actual_edge) in told.into_iter().zip(actual) {
        assert!(
            (told_edge - f64::from(actual_edge)).abs() <= 2.0,
            "the panel area {told:?} is not the panel's window {actual:?}"
        );
    }
}

#[test]
#[ignore = "needs a display: scripts/display-tests.sh runs it"]
fn the_screen_capturer_leaves_the_dimmed_overlay_and_the_panel_out_of_its_screenshots() {
    // Setup SUT
    let _window_beneath = WindowBeneath::in_front();
    let user_interface = UserInterface::start(UserInterfaceConfiguration {
        shortcut: HotKey::new(None, Code::F9),
        shortcut_mode: ShortcutMode::PressTwice,
        language: Language::English,
    });
    let screenshot_before = GdiScreenCapturer::new().capture().unwrap();
    user_interface
        .show_settled(Phase::Looking { request: Request::parse("Scan a document").unwrap(), told_to_wait: false });

    // Exercise
    let screenshot = GdiScreenCapturer::new().capture().unwrap();

    // Verify
    let differing_pixels = differing_pixels(&screenshot_before, &screenshot);
    let pixels = (screenshot.width * screenshot.height) as usize;
    assert!(
        differing_pixels * 100 < pixels,
        "{differing_pixels} of {pixels} pixels changed, within {:?}",
        differing_bounds(&screenshot_before, &screenshot)
    );
}

#[test]
#[ignore = "needs a display: scripts/display-tests.sh runs it"]
fn during_a_remote_support_session_a_screenshot_shows_the_ring_around_the_helpers_pointer_where_it_is() {
    // Setup SUT
    let _window_beneath = WindowBeneath::in_front();
    let user_interface = UserInterface::start(UserInterfaceConfiguration {
        shortcut: HotKey::new(None, Code::F9),
        shortcut_mode: ShortcutMode::PressTwice,
        language: Language::English,
    });
    let pointer = PixelRect { x: 60.0, y: 60.0, width: 90.0, height: 40.0 };

    // Exercise
    user_interface.show_settled(Phase::RemoteSupportSession {
        helper: Helper { id: "marta".to_string(), name: "Marta".to_string(), photo: None },
        remote_support_session_phase: RemoteSupportSessionPhase::Connected {
            pointer: Some(pointer),
            microphone_on: true,
            helper_voice: HelperVoice { microphone_on: true, level: 0.0 },
        },
    });
    let screenshot = GdiScreenCapturer::new().capture().unwrap();

    // Verify
    let middle = ((pointer.x + pointer.width / 2.0) as u32, (pointer.y + pointer.height / 2.0) as u32);
    let (min, max) = white_hole_around(&screenshot, middle).expect("no ring closes the dimming around the pointer");
    let hole_middle = (f64::from(min.0 + max.0 + 1) / 2.0, f64::from(min.1 + max.1 + 1) / 2.0);
    let pointer_middle = (pointer.x + pointer.width / 2.0, pointer.y + pointer.height / 2.0);
    assert!(
        (hole_middle.0 - pointer_middle.0).abs() <= 2.0 && (hole_middle.1 - pointer_middle.1).abs() <= 2.0,
        "the hole, from {min:?} to {max:?}, is not centred on the pointer, centred on {pointer_middle:?}"
    );
    assert!(
        f64::from(max.0 - min.0 + 1) >= pointer.width && f64::from(max.1 - min.1 + 1) >= pointer.height,
        "the hole, from {min:?} to {max:?}, is smaller than the pointer"
    );
}

/// The user interface, running on a thread of its own until the test's
/// process ends, as the desktop app runs it, with the states that the test
/// publishes, and the commands that it sends.
struct UserInterface {
    published_state: PublishedState,
    commands: Receiver<Command>,
    /// Kept, so that the user interface never sees the configurations end.
    _configurations: Sender<UserInterfaceConfiguration>,
    overlay_window: HWND,
}

impl UserInterface {
    /// Starts it with `user_interface_configuration`, and waits until its
    /// overlay shows.
    fn start(user_interface_configuration: UserInterfaceConfiguration) -> UserInterface {
        let published_state =
            PublishedState::new(State { phase: Phase::Idle, voice: Voice::Silent, update_waiting: false });
        let (command_sender, commands) = mpsc::channel();
        let (configuration_sender, configurations) = mpsc::channel();
        let user_interface_published_state = published_state.clone();
        thread::spawn(move || {
            let ended = run_user_interface(
                user_interface_published_state,
                command_sender,
                user_interface_configuration,
                configurations,
                Arc::new(|| {}),
            );
            eprintln!("the user interface ended: {ended:?}");
        });
        let deadline = Instant::now() + START_TIMEOUT;
        // Between AI support sessions only the overlay shows.
        let overlay_window = loop {
            if let Some(overlay_window) = titled_shown_windows_of_this_process()
                .into_iter()
                .find(|window| *window != WindowBeneath::shared_window())
            {
                break overlay_window;
            }
            assert!(Instant::now() < deadline, "the overlay never showed");
            thread::sleep(Duration::from_millis(100));
        };
        UserInterface { published_state, commands, _configurations: configuration_sender, overlay_window }
    }

    /// Publishes `phase`, and waits until the panel has settled, where it
    /// returns it, in the primary display's pixels.
    fn show_settled(&self, phase: Phase) -> PixelRect {
        self.published_state.publish(State { phase, voice: Voice::Silent, update_waiting: false });
        let deadline = Instant::now() + START_TIMEOUT;
        let mut panel_area = None;
        loop {
            match self.commands.recv_timeout(SETTLING_TIME) {
                Ok(Command::SetPanelArea(area)) => panel_area = Some(area),
                Ok(_other_command) => {}
                Err(RecvTimeoutError::Timeout) if panel_area.is_some() => break,
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => panic!("the user interface ended"),
            }
            assert!(Instant::now() < deadline, "the panel never settled");
        }
        panel_area.unwrap()
    }

    /// The panel's window: the window of this process with a title, other
    /// than the overlay's and the test's, that shows.
    fn panel_window(&self) -> Option<HWND> {
        titled_shown_windows_of_this_process()
            .into_iter()
            .find(|window| *window != self.overlay_window && *window != WindowBeneath::shared_window())
    }

    /// The next command, other than where the panel is, that arrives within
    /// `timeout`.
    fn next_command_but_the_panel_area(&self, timeout: Duration) -> Option<Command> {
        let deadline = Instant::now() + timeout;
        while let Some(timeout) = deadline.checked_duration_since(Instant::now()) {
            match self.commands.recv_timeout(timeout) {
                Ok(Command::SetPanelArea(_)) => {}
                Ok(command) => return Some(command),
                Err(_) => return None,
            }
        }
        None
    }

    /// Clicks down the middle of `panel_area`, from its bottom, where a
    /// panel's button is, every few pixels, until the user interface sends
    /// `wanted`, which it returns, or the panel's top. A click may take longer
    /// than `CLICK_INTERVAL` to arrive: its command then comes while waiting
    /// after a later click, or after the last one.
    fn click_down_the_middle_until(&self, panel_area: PixelRect, wanted: &Command) -> Option<Command> {
        let display = primary_display_rect();
        let x = display.left + (panel_area.x + panel_area.width / 2.0) as i32;
        let mut heights: VecDeque<i32> =
            ((panel_area.y as i32 + 4)..(panel_area.y + panel_area.height) as i32 - 4).rev().step_by(8).collect();
        while let Some(y) = heights.pop_front() {
            click(x, display.top + y);
            let timeout = if heights.is_empty() { CLICK_DELIVERY_TIMEOUT } else { CLICK_INTERVAL };
            let command = self.next_command_but_the_panel_area(timeout);
            if command.as_ref() == Some(wanted) {
                return command;
            }
        }
        None
    }
}

/// The clicks and the losses of activation that the window of the test has
/// seen: there is one per process.
static WINDOW_BENEATH_CLICKS: AtomicUsize = AtomicUsize::new(0);
static WINDOW_BENEATH_DEACTIVATIONS: AtomicUsize = AtomicUsize::new(0);
static WINDOW_BENEATH: OnceLock<AtomicIsize> = OnceLock::new();

/// A white window as large as the primary display's work area, so that
/// Windows takes it for no full-screen application, of a thread of its own,
/// which stands for the application the user works in: it counts its clicks,
/// and the times it stopped being the active window or lost the keyboard's
/// focus, as an application whose open menu would close.
struct WindowBeneath;

impl WindowBeneath {
    /// Shows it, and brings it to the front with a click, as Windows lets
    /// only the user's input choose the window in front. It is made topmost
    /// for the click, so that no window of the runner's session covers it,
    /// then made an ordinary window again, as the user's application is.
    fn in_front() -> WindowBeneath {
        // SAFETY: a plain change of the test process, before it makes a window.
        unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
        let (window_sender, window_receiver) = mpsc::channel();
        thread::spawn(move || run_window_beneath(window_sender));
        let window = window_receiver.recv().expect("the window of the test was made") as HWND;
        WINDOW_BENEATH.get_or_init(|| AtomicIsize::new(window as isize));
        let work_area = work_area_rect();
        let deadline = Instant::now() + START_TIMEOUT;
        while foreground_window() != window {
            click(
                work_area.left + (work_area.right - work_area.left) / 2,
                work_area.top + (work_area.bottom - work_area.top) / 2,
            );
            thread::sleep(Duration::from_millis(300));
            assert!(Instant::now() < deadline, "the window of the test never came to the front");
        }
        // SAFETY: a plain change of the window's order, which neither moves,
        // resizes nor activates it.
        unsafe {
            SetWindowPos(window, HWND_NOTOPMOST, 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE);
        }
        WINDOW_BENEATH_DEACTIVATIONS.store(0, Ordering::SeqCst);
        WindowBeneath
    }

    fn shared_window() -> HWND {
        WINDOW_BENEATH.get().map_or(std::ptr::null_mut(), |window| window.load(Ordering::SeqCst) as HWND)
    }

    fn window(&self) -> HWND {
        WindowBeneath::shared_window()
    }

    fn clicks(&self) -> usize {
        WINDOW_BENEATH_CLICKS.load(Ordering::SeqCst)
    }

    fn deactivations(&self) -> usize {
        WINDOW_BENEATH_DEACTIVATIONS.load(Ordering::SeqCst)
    }

    /// Whether a click has reached it since it had seen `clicks_before`,
    /// within the time a click takes.
    fn clicked_since(&self, clicks_before: usize) -> bool {
        let deadline = Instant::now() + CLICK_DELIVERY_TIMEOUT;
        while self.clicks() == clicks_before {
            if Instant::now() > deadline {
                return false;
            }
            thread::sleep(Duration::from_millis(20));
        }
        true
    }
}

/// Runs the window of the test, whose handle it sends as a number, which a
/// thread may hold while another uses it.
fn run_window_beneath(window_sender: mpsc::Sender<isize>) {
    let class_name: Vec<u16> = "CyranoTestWindowBeneath".encode_utf16().chain([0]).collect();
    let display = work_area_rect();
    // SAFETY: the class's strings outlive the window, which lives until the
    // process ends; the message structure is the loop's own.
    unsafe {
        let instance = GetModuleHandleW(std::ptr::null());
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(window_beneath_procedure),
            hInstance: instance,
            lpszClassName: class_name.as_ptr(),
            hbrBackground: GetStockObject(WHITE_BRUSH),
            ..WNDCLASSW::default()
        });
        let window = CreateWindowExW(
            WS_EX_TOPMOST,
            class_name.as_ptr(),
            class_name.as_ptr(),
            WS_POPUP | WS_VISIBLE,
            display.left,
            display.top,
            display.right - display.left,
            display.bottom - display.top,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            instance,
            std::ptr::null(),
        );
        let _ = window_sender.send(window as isize);
        let mut message = MSG::default();
        while GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}

unsafe extern "system" fn window_beneath_procedure(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_LBUTTONDOWN => {
            WINDOW_BENEATH_CLICKS.fetch_add(1, Ordering::SeqCst);
        }
        WM_ACTIVATE if (wparam & 0xFFFF) as u32 == WA_INACTIVE => {
            WINDOW_BENEATH_DEACTIVATIONS.fetch_add(1, Ordering::SeqCst);
        }
        WM_KILLFOCUS => {
            WINDOW_BENEATH_DEACTIVATIONS.fetch_add(1, Ordering::SeqCst);
        }
        _other_message => {}
    }
    // SAFETY: the message as the window received it.
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

/// The primary display's rectangle, in the screen's pixels.
fn primary_display_rect() -> RECT {
    // SAFETY: a plain change of the test process, then plain queries into a
    // structure of the size that its first field says.
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let primary_monitor = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        let mut monitor_info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..MONITORINFO::default() };
        assert_ne!(GetMonitorInfoW(primary_monitor, &mut monitor_info), 0, "the primary display is unknown");
        monitor_info.rcMonitor
    }
}

/// A point near a corner of the primary display's work area, from the
/// display's top-left corner, outside `panel_area`, which the panel and the
/// mascot may stretch across most of a small display.
fn corner_outside(panel_area: PixelRect) -> (i32, i32) {
    let display = primary_display_rect();
    let work_area = work_area_rect();
    let (left, top) = (work_area.left - display.left + 10, work_area.top - display.top + 10);
    let (right, bottom) = (work_area.right - display.left - 10, work_area.bottom - display.top - 10);
    [(left, top), (right, top), (left, bottom), (right, bottom)]
        .into_iter()
        .find(|&(x, y)| {
            let (x, y) = (f64::from(x), f64::from(y));
            x < panel_area.x
                || x > panel_area.x + panel_area.width
                || y < panel_area.y
                || y > panel_area.y + panel_area.height
        })
        .expect("the panel covers every corner of the display")
}

/// The left, top, right and bottom edges of `rect`.
fn edges(rect: RECT) -> (i32, i32, i32, i32) {
    (rect.left, rect.top, rect.right, rect.bottom)
}

fn window_rect(window: HWND) -> RECT {
    let mut rect = RECT::default();
    // SAFETY: a plain query into a rectangle.
    unsafe { GetWindowRect(window, &mut rect) };
    rect
}

fn foreground_window() -> HWND {
    // SAFETY: a plain query.
    unsafe { GetForegroundWindow() }
}

/// The top-level windows of this process that have a title and show: the
/// overlay, the panel and the test's, but not the hidden windows of winit,
/// the tray icon and the shortcuts.
fn titled_shown_windows_of_this_process() -> Vec<HWND> {
    let mut windows: Vec<HWND> = Vec::new();
    // SAFETY: the callback receives the vector, which outlives the call, as
    // its parameter, and is called only during it.
    unsafe { EnumWindows(Some(collect_titled_shown_window_of_this_process), (&raw mut windows) as LPARAM) };
    windows
}

unsafe extern "system" fn collect_titled_shown_window_of_this_process(window: HWND, windows: LPARAM) -> BOOL {
    let mut process_id = 0;
    // SAFETY: plain queries; the vector that
    // `titled_shown_windows_of_this_process` passes.
    unsafe {
        GetWindowThreadProcessId(window, &mut process_id);
        if process_id == GetCurrentProcessId() && IsWindowVisible(window) != 0 && GetWindowTextLengthW(window) > 0 {
            (*(windows as *mut Vec<HWND>)).push(window);
        }
    }
    1
}

/// The primary display's work area, without the taskbar, in the screen's
/// pixels.
fn work_area_rect() -> RECT {
    // SAFETY: as in `primary_display_rect`.
    unsafe {
        let primary_monitor = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        let mut monitor_info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..MONITORINFO::default() };
        assert_ne!(GetMonitorInfoW(primary_monitor, &mut monitor_info), 0, "the primary display is unknown");
        monitor_info.rcWork
    }
}

/// Opens the tray icon's menu, as a click of the left button on the icon
/// does, and returns the menu's window once it shows. The notification area
/// tells the icon's window of the click with the icon's callback message,
/// which the test sends in its place. Its number, 6002, is tray-icon's own
/// private constant (`WM_USER_TRAYICON`): check it at each upgrade of
/// tray-icon, though this fails if no menu shows. The menu runs its modal loop
/// on the tray icon's thread.
fn open_tray_menu() -> HWND {
    const TRAY_ICON_CALLBACK_MESSAGE: u32 = 6002;
    let tray_icon_window =
        windows_of_this_process_of_class("tray_icon_app").into_iter().next().expect("the tray icon has a window");
    // SAFETY: a message to a window of this process.
    unsafe { PostMessageW(tray_icon_window, TRAY_ICON_CALLBACK_MESSAGE, 0, WM_LBUTTONUP as LPARAM) };
    let deadline = Instant::now() + START_TIMEOUT;
    loop {
        if let Some(menu_window) = windows_of_this_process_of_class(MENU_WINDOW_CLASS).into_iter().next() {
            return menu_window;
        }
        assert!(Instant::now() < deadline, "the tray menu never opened");
        thread::sleep(Duration::from_millis(50));
    }
}

/// Closes the open tray menu with Escape, and waits until it is gone.
fn close_tray_menu() {
    press_key(VK_ESCAPE);
    let deadline = Instant::now() + START_TIMEOUT;
    while !windows_of_this_process_of_class(MENU_WINDOW_CLASS).is_empty() {
        assert!(Instant::now() < deadline, "the tray menu never closed");
        thread::sleep(Duration::from_millis(50));
    }
    thread::sleep(SETTLING_TIME);
}

/// How many items the menu of `menu_window`, a window of a menu that shows,
/// holds, separators included.
fn menu_item_count(menu_window: HWND) -> i32 {
    // SAFETY: a plain query of a window of this process, then of its menu.
    unsafe {
        let menu = SendMessageW(menu_window, MN_GETHMENU, 0, 0) as HMENU;
        GetMenuItemCount(menu)
    }
}

/// Presses and releases `virtual_key`, as the user's keyboard would.
fn press_key(virtual_key: VIRTUAL_KEY) {
    let key_input = |flags| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: virtual_key, dwFlags: flags, ..KEYBDINPUT::default() } },
    };
    // SAFETY: plain input, of the size given.
    unsafe {
        SendInput(1, &key_input(0), size_of::<INPUT>() as i32);
        SendInput(1, &key_input(KEYEVENTF_KEYUP), size_of::<INPUT>() as i32);
    }
}

/// Whether `upper` is above `lower` in the order of the top-level windows.
fn stacked_above(upper: HWND, lower: HWND) -> bool {
    let mut window = upper;
    while !window.is_null() {
        // SAFETY: a plain query of the order of the top-level windows.
        window = unsafe { GetWindow(window, GW_HWNDNEXT) };
        if window == lower {
            return true;
        }
    }
    false
}

/// The top-level windows of the class `class_name`, of any process.
fn windows_of_class(class_name: &str) -> Vec<HWND> {
    let class_name: Vec<u16> = class_name.encode_utf16().chain([0]).collect();
    let mut windows = Vec::new();
    let mut window = std::ptr::null_mut();
    loop {
        // SAFETY: plain queries, with a NUL-terminated class name.
        window = unsafe { FindWindowExW(std::ptr::null_mut(), window, class_name.as_ptr(), std::ptr::null()) };
        if window.is_null() {
            return windows;
        }
        windows.push(window);
    }
}

/// The top-level windows of this process of the class `class_name`.
fn windows_of_this_process_of_class(class_name: &str) -> Vec<HWND> {
    let mut windows = windows_of_class(class_name);
    windows.retain(|window| {
        let mut process_id = 0;
        // SAFETY: plain queries.
        unsafe {
            GetWindowThreadProcessId(*window, &mut process_id);
            process_id == GetCurrentProcessId()
        }
    });
    windows
}

/// Clicks the left button at `x` and `y`, in the screen's pixels, as the
/// user's mouse would.
fn click(x: i32, y: i32) {
    let button_input = |flags| INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 { mi: MOUSEINPUT { dwFlags: flags, ..MOUSEINPUT::default() } },
    };
    // SAFETY: plain input, of the size given.
    unsafe {
        SetCursorPos(x, y);
        thread::sleep(Duration::from_millis(50));
        SendInput(1, &button_input(MOUSEEVENTF_LEFTDOWN), size_of::<INPUT>() as i32);
        thread::sleep(Duration::from_millis(50));
        SendInput(1, &button_input(MOUSEEVENTF_LEFTUP), size_of::<INPUT>() as i32);
    }
}

fn pixel(screenshot: &Screenshot, x: u32, y: u32) -> [i32; 3] {
    let offset = ((y * screenshot.width + x) * 4) as usize;
    [0, 1, 2].map(|channel| i32::from(screenshot.rgba[offset + channel]))
}

fn same_colour(first: [i32; 3], second: [i32; 3]) -> bool {
    first.iter().zip(second).all(|(first, second)| (first - second).abs() <= CHANNEL_TOLERANCE)
}

fn differing_pixels(before: &Screenshot, after: &Screenshot) -> usize {
    (0..after.height)
        .flat_map(|y| (0..after.width).map(move |x| (x, y)))
        .filter(|&(x, y)| !same_colour(pixel(before, x, y), pixel(after, x, y)))
        .count()
}

/// The smallest rectangle, its left, top, right and bottom, that holds every
/// pixel that differs between `before` and `after`.
fn differing_bounds(before: &Screenshot, after: &Screenshot) -> Option<(u32, u32, u32, u32)> {
    (0..after.height)
        .flat_map(|y| (0..after.width).map(move |x| (x, y)))
        .filter(|&(x, y)| !same_colour(pixel(before, x, y), pixel(after, x, y)))
        .fold(None, |bounds, (x, y)| match bounds {
            None => Some((x, y, x, y)),
            Some((left, top, right, bottom)) => Some((left.min(x), top.min(y), right.max(x), bottom.max(y))),
        })
}

/// The bounds of the white pixels connected to `middle`, which is white, or
/// `None` when it is not, or when they reach the screenshot's edge, as with
/// no ring to close them.
fn white_hole_around(screenshot: &Screenshot, middle: (u32, u32)) -> Option<((u32, u32), (u32, u32))> {
    const WHITE: [i32; 3] = [255, 255, 255];
    if !same_colour(pixel(screenshot, middle.0, middle.1), WHITE) {
        return None;
    }
    let mut seen = HashSet::from([middle]);
    let mut queue = VecDeque::from([middle]);
    let (mut min, mut max) = (middle, middle);
    while let Some((x, y)) = queue.pop_front() {
        if x == 0 || y == 0 || x + 1 == screenshot.width || y + 1 == screenshot.height {
            return None;
        }
        min = (min.0.min(x), min.1.min(y));
        max = (max.0.max(x), max.1.max(y));
        for next in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
            if same_colour(pixel(screenshot, next.0, next.1), WHITE) && seen.insert(next) {
                queue.push_back(next);
            }
        }
    }
    Some((min, max))
}
