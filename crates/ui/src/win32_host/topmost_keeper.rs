use std::cell::Cell;

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, GetWindowThreadProcessId, HWND_TOPMOST, IsWindowVisible, KillTimer, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOOWNERZORDER, SWP_NOSIZE, SetTimer, SetWindowPos,
};

use crate::win32_host::windows_of_class::windows_of_class;

/// How often the windows are raised again, in milliseconds.
const RAISE_INTERVAL: u32 = 50;

thread_local! {
    /// The overlay's window, whose windows `TopmostKeeper` raises, while one
    /// lives on this thread.
    static KEPT_OVERLAY_WINDOW: Cell<HWND> = const { Cell::new(std::ptr::null_mut()) };
}

/// Keeps the windows above every other always-on-top window that Windows
/// lets an application stay above, until dropped: it raises them as it
/// starts, then every [`RAISE_INTERVAL`]. Windows raises the taskbar above
/// them a moment after another window comes to the front, where it would hide
/// a target in the taskbar, such as the Start button, and the ring around
/// it; and a popup menu of another application, which a step may point at,
/// opens above them. Raising them changes no focus. They are not raised while
/// the tray icon's menu is open, which they would cover.
///
/// It waits for no event of Windows's: on GitHub's runners, in about half
/// of the first starts of the user interface, a hook on the changes of the
/// foreground window was never told of one, and the taskbar stayed above the
/// overlay.
///
/// Windows keeps some of its own surfaces above every application's window
/// that is always on top, whatever it does: the Start menu, Search, the
/// notification centre, Quick Settings, the Task View and the Alt+Tab
/// switcher, as run on Windows Server 2025. While one is open, it covers the
/// overlay and the panel, and the taskbar shows above them. By Windows's
/// documentation, which nobody here has verified, only an application with
/// UI Access may stay above those, which Windows grants only to an executable
/// that asks for it in its manifest, is signed, and runs from a secure
/// location such as Program Files (see `docs/ARCHITECTURE.md`).
pub(crate) struct TopmostKeeper {
    /// The thread's timer that raises the windows, 0 if Windows made none.
    raise_timer: usize,
}

impl TopmostKeeper {
    /// Raises the windows of `overlay_window`'s class, on this thread, from
    /// now on.
    pub(crate) fn start(overlay_window: HWND) -> TopmostKeeper {
        KEPT_OVERLAY_WINDOW.set(overlay_window);
        raise_windows();
        // SAFETY: a timer of this thread's, which its message loop, which
        // winit runs, delivers to a function of the program, until the drop.
        let raise_timer = unsafe { SetTimer(std::ptr::null_mut(), 0, RAISE_INTERVAL, Some(raise_again)) };
        if raise_timer == 0 {
            eprintln!("cyrano: the windows may fall behind the taskbar: {}", std::io::Error::last_os_error());
        }
        TopmostKeeper { raise_timer }
    }
}

impl Drop for TopmostKeeper {
    fn drop(&mut self) {
        if self.raise_timer != 0 {
            // SAFETY: the thread's own timer, which `start` set.
            unsafe { KillTimer(std::ptr::null_mut(), self.raise_timer) };
        }
        KEPT_OVERLAY_WINDOW.set(std::ptr::null_mut());
    }
}

/// Raises the panel's window to the top, then the overlay's right beneath
/// it, so that the overlay never covers the panel in between.
fn raise_windows() {
    let overlay_window = KEPT_OVERLAY_WINDOW.get();
    if overlay_window.is_null() || own_menu_shown() {
        return;
    }
    let mut above_overlay = HWND_TOPMOST;
    for window in windows_of_class(overlay_window) {
        if window != overlay_window {
            place_beneath(HWND_TOPMOST, window);
            above_overlay = window;
        }
    }
    place_beneath(above_overlay, overlay_window);
}

/// Places `window`, one of this thread's, right beneath `window_above`, or
/// above every other for `HWND_TOPMOST`.
fn place_beneath(window_above: HWND, window: HWND) {
    // SAFETY: a plain change of the order of this thread's windows, which
    // neither moves, resizes nor activates them.
    unsafe {
        SetWindowPos(window, window_above, 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOOWNERZORDER | SWP_NOSIZE);
    }
}

/// Whether `window` belongs to this process, the desktop app's.
fn own_window(window: HWND) -> bool {
    let mut process_id = 0;
    // SAFETY: a plain query, which leaves the ID 0 for a window that is gone.
    unsafe { GetWindowThreadProcessId(window, &mut process_id) };
    process_id == std::process::id()
}

/// Whether a menu of this process shows, as the tray icon's does: Windows
/// makes every popup menu a top-level window of the class `#32768`.
fn own_menu_shown() -> bool {
    let menu_class: Vec<u16> = "#32768".encode_utf16().chain([0]).collect();
    let mut menu_window: HWND = std::ptr::null_mut();
    loop {
        // SAFETY: plain queries of the top-level windows of the class, after
        // the one found last.
        menu_window =
            unsafe { FindWindowExW(std::ptr::null_mut(), menu_window, menu_class.as_ptr(), std::ptr::null()) };
        if menu_window.is_null() {
            return false;
        }
        // SAFETY: a plain query.
        if unsafe { IsWindowVisible(menu_window) } != 0 && own_window(menu_window) {
            return true;
        }
    }
}

unsafe extern "system" fn raise_again(_window: HWND, _message: u32, _timer: usize, _time: u32) {
    raise_windows();
}
