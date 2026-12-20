use std::cell::Cell;

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EVENT_SYSTEM_FOREGROUND, HWND_TOPMOST, KillTimer, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOOWNERZORDER, SWP_NOSIZE,
    SetTimer, SetWindowPos, WINEVENT_OUTOFCONTEXT,
};

use crate::win32_host::windows_of_class::windows_of_class;

/// How often the windows are raised again after another window came to the
/// front, as the foreground window, in milliseconds, and how many times: for
/// a second.
const RAISE_INTERVAL: u32 = 50;
const RAISES_AFTER_FOREGROUND_CHANGE: u32 = 20;

thread_local! {
    /// The overlay's window, whose windows `TopmostKeeper` raises, while one
    /// lives on this thread.
    static KEPT_OVERLAY_WINDOW: Cell<HWND> = const { Cell::new(std::ptr::null_mut()) };
    /// The thread's timer that raises the windows again, 0 while none runs,
    /// and how many raises it has left.
    static RAISE_TIMER: Cell<usize> = const { Cell::new(0) };
    static RAISES_LEFT: Cell<u32> = const { Cell::new(0) };
}

/// Keeps the windows above every other always-on-top window that Windows
/// lets an application stay above, until dropped. Windows raises the
/// taskbar above them whenever another window comes to the front, where it
/// would hide a target in the taskbar, such as the Start button, and the ring
/// around it. It does so a moment after the foreground changes, at no fixed
/// time: the windows are raised at once, then again every 50 ms for a
/// second. Raising them changes no foreground, so it starts no new round.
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
    foreground_hook: HWINEVENTHOOK,
}

impl TopmostKeeper {
    /// Raises the windows of `overlay_window`'s class, on this thread, each
    /// time an application comes to the front.
    pub(crate) fn start(overlay_window: HWND) -> TopmostKeeper {
        KEPT_OVERLAY_WINDOW.set(overlay_window);
        // SAFETY: a hook of this thread's, whose events come through its
        // message loop, which winit runs, to a function of the program; it
        // is removed when this is dropped.
        let foreground_hook = unsafe {
            SetWinEventHook(
                EVENT_SYSTEM_FOREGROUND,
                EVENT_SYSTEM_FOREGROUND,
                std::ptr::null_mut(),
                Some(raise_on_foreground_change),
                0,
                0,
                // The desktop app's own processes too: raising the windows
                // changes no foreground, and so starts no new round.
                WINEVENT_OUTOFCONTEXT,
            )
        };
        if foreground_hook.is_null() {
            eprintln!("cyrano: the windows may fall behind the taskbar: {}", std::io::Error::last_os_error());
        }
        TopmostKeeper { foreground_hook }
    }
}

impl Drop for TopmostKeeper {
    fn drop(&mut self) {
        if !self.foreground_hook.is_null() {
            // SAFETY: the hook that `start` set.
            unsafe { UnhookWinEvent(self.foreground_hook) };
        }
        stop_raise_timer();
        KEPT_OVERLAY_WINDOW.set(std::ptr::null_mut());
    }
}

fn raise_windows() {
    let overlay_window = KEPT_OVERLAY_WINDOW.get();
    if overlay_window.is_null() {
        return;
    }
    let windows = windows_of_class(overlay_window);
    let raised_windows =
        std::iter::once(overlay_window).chain(windows.into_iter().filter(|window| *window != overlay_window));
    for window in raised_windows {
        // SAFETY: a plain change of the order of this thread's windows,
        // which neither moves, resizes nor activates them.
        unsafe {
            SetWindowPos(
                window,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOOWNERZORDER | SWP_NOSIZE,
            );
        }
    }
}

fn stop_raise_timer() {
    let raise_timer = RAISE_TIMER.replace(0);
    if raise_timer != 0 {
        // SAFETY: the thread's own timer, which `raise_on_foreground_change`
        // set.
        unsafe { KillTimer(std::ptr::null_mut(), raise_timer) };
    }
}

unsafe extern "system" fn raise_on_foreground_change(
    _hook: HWINEVENTHOOK,
    _event: u32,
    _window: HWND,
    _object_id: i32,
    _child_id: i32,
    _event_thread: u32,
    _event_time: u32,
) {
    raise_windows();
    RAISES_LEFT.set(RAISES_AFTER_FOREGROUND_CHANGE);
    if RAISE_TIMER.get() == 0 {
        // SAFETY: a timer of this thread's, which its message loop delivers
        // to a function of the program, until `raise_again` or the drop of
        // the `TopmostKeeper` stops it.
        RAISE_TIMER.set(unsafe { SetTimer(std::ptr::null_mut(), 0, RAISE_INTERVAL, Some(raise_again)) });
    }
}

unsafe extern "system" fn raise_again(_window: HWND, _message: u32, _timer: usize, _time: u32) {
    raise_windows();
    let raises_left = RAISES_LEFT.get().saturating_sub(1);
    RAISES_LEFT.set(raises_left);
    if raises_left == 0 {
        stop_raise_timer();
    }
}
