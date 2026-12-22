//! Tests against the Windows display, which only an interactive session has,
//! as GitHub's Windows runners do: not the session of the services.
//! `scripts/display-tests.sh` runs them, one at a time, since one of them
//! covers the screen.
#![cfg(target_os = "windows")]

use std::time::{Duration, Instant};

use cyrano_ai_support_session::{ScreenCapturer, Screenshot};
use cyrano_gdi_screen_capturer::GdiScreenCapturer;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Gdi::{
    CreateSolidBrush, DEVMODEW, ENUM_CURRENT_SETTINGS, EnumDisplaySettingsW, UpdateWindow,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForSystem, SetThreadDpiAwarenessContext,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetSystemMetrics, MSG, PM_REMOVE, PeekMessageW,
    RegisterClassW, SM_CXSCREEN, SM_CYSCREEN, TranslateMessage, WNDCLASSW, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
    WS_VISIBLE,
};

/// How long the window that covers the screen may take to appear.
const WINDOW_TIMEOUT: Duration = Duration::from_secs(10);

/// `text` as a NUL-terminated UTF-16 string.
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// Handles the messages that wait for this thread's windows, which paint
/// them.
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

/// What a covering window covers of the primary display.
#[derive(Clone, Copy)]
enum Coverage {
    WholeDisplay,
    TopHalf,
}

/// A borderless window of one colour, above every other, over the primary
/// display or its top half, which this thread paints while it pumps its
/// messages. It closes when dropped.
struct CoveringWindow {
    window: HWND,
}

impl CoveringWindow {
    fn open([red, green, blue]: [u8; 3], coverage: Coverage) -> CoveringWindow {
        // A class of each colour, which its background brush paints: a class
        // stays registered until the process ends.
        let class_name = wide(&format!("CyranoCoveringWindow{red:02X}{green:02X}{blue:02X}"));
        // SAFETY: the class's strings live until the window is made, and the
        // window lives until the value is dropped.
        let window = unsafe {
            // The size of the primary display in its own pixels.
            SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let instance = GetModuleHandleW(std::ptr::null());
            let window_class = WNDCLASSW {
                lpfnWndProc: Some(DefWindowProcW),
                hInstance: instance,
                hbrBackground: CreateSolidBrush(u32::from_le_bytes([red, green, blue, 0])),
                lpszClassName: class_name.as_ptr(),
                ..WNDCLASSW::default()
            };
            RegisterClassW(&window_class);
            let display_height = GetSystemMetrics(SM_CYSCREEN);
            let height = match coverage {
                Coverage::WholeDisplay => display_height,
                Coverage::TopHalf => display_height / 2,
            };
            let window = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                class_name.as_ptr(),
                class_name.as_ptr(),
                WS_POPUP | WS_VISIBLE,
                0,
                0,
                GetSystemMetrics(SM_CXSCREEN),
                height,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                instance,
                std::ptr::null(),
            );
            assert!(!window.is_null(), "no covering window: {}", std::io::Error::last_os_error());
            UpdateWindow(window);
            window
        };
        pump_messages();
        CoveringWindow { window }
    }
}

impl Drop for CoveringWindow {
    fn drop(&mut self) {
        // SAFETY: the window that this thread made.
        unsafe { DestroyWindow(self.window) };
        pump_messages();
    }
}

/// The colour of the screenshot's pixel at `(x, y)`.
fn colour_at(screenshot: &Screenshot, x: u32, y: u32) -> [u8; 3] {
    let offset = ((y * screenshot.width + x) * 4) as usize;
    [screenshot.rgba[offset], screenshot.rgba[offset + 1], screenshot.rgba[offset + 2]]
}

/// The colours a little inside two opposite corners of the screenshot.
fn corner_colours(screenshot: &Screenshot) -> [[u8; 3]; 2] {
    [colour_at(screenshot, 8, 8), colour_at(screenshot, screenshot.width - 9, screenshot.height - 9)]
}

/// The colours at a quarter and at three quarters of the screenshot's
/// height, at its left: above the taskbar, which Windows brings back above a
/// window that covers the display once another window is in front.
fn upper_and_lower_colours(screenshot: &Screenshot) -> [[u8; 3]; 2] {
    [colour_at(screenshot, 8, screenshot.height / 4), colour_at(screenshot, 8, screenshot.height * 3 / 4)]
}

#[test]
#[ignore = "needs the Windows display of an interactive session: scripts/display-tests.sh runs it"]
fn a_screenshot_shows_the_colour_of_a_window_that_covers_the_screen() {
    // Setup SUT
    let screen_capturer = GdiScreenCapturer::new();

    // Exercise
    let colour = [0x35, 0x59, 0x7A];
    let covering_window = CoveringWindow::open(colour, Coverage::WholeDisplay);
    // The desktop's compositor shows the window at its next frame: until
    // then, the screenshots show the desktop.
    let deadline = Instant::now() + WINDOW_TIMEOUT;
    let mut screenshot = screen_capturer.capture().unwrap();
    while corner_colours(&screenshot) != [colour, colour] && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(100));
        pump_messages();
        screenshot = screen_capturer.capture().unwrap();
    }
    drop(covering_window);

    // Verify
    assert_eq!(corner_colours(&screenshot), [colour, colour]);
}

#[test]
#[ignore = "needs the Windows display of an interactive session: scripts/display-tests.sh runs it"]
fn a_screenshot_shows_the_top_of_the_display_in_its_first_rows() {
    // Setup SUT
    let screen_capturer = GdiScreenCapturer::new();

    // Exercise
    let (bottom_colour, top_colour) = ([0x35, 0x59, 0x7A], [0xE0, 0x9A, 0x2B]);
    let bottom_window = CoveringWindow::open(bottom_colour, Coverage::WholeDisplay);
    let top_window = CoveringWindow::open(top_colour, Coverage::TopHalf);
    let deadline = Instant::now() + WINDOW_TIMEOUT;
    let mut screenshot = screen_capturer.capture().unwrap();
    while upper_and_lower_colours(&screenshot) != [top_colour, bottom_colour] && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(100));
        pump_messages();
        screenshot = screen_capturer.capture().unwrap();
    }
    drop((top_window, bottom_window));

    // Verify
    assert_eq!(upper_and_lower_colours(&screenshot), [top_colour, bottom_colour]);
}

#[test]
#[ignore = "needs the Windows display of an interactive session: scripts/display-tests.sh runs it"]
fn a_screenshot_is_as_large_as_the_primary_display_in_pixels() {
    // Setup SUT
    let screen_capturer = GdiScreenCapturer::new();

    // Exercise
    let screenshot = screen_capturer.capture().unwrap();

    // Verify
    let mut display_mode = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..DEVMODEW::default() };
    // SAFETY: the structure is the size that it says; the system's DPI is
    // the primary display's for a thread aware of DPI.
    let system_dpi = unsafe {
        assert_ne!(EnumDisplaySettingsW(std::ptr::null(), ENUM_CURRENT_SETTINGS, &mut display_mode), 0);
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        GetDpiForSystem()
    };
    assert_eq!(
        (screenshot.width, screenshot.height, screenshot.scale_factor),
        (display_mode.dmPelsWidth, display_mode.dmPelsHeight, f64::from(system_dpi) / 96.0)
    );
}
