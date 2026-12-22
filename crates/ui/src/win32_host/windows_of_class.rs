use windows_sys::Win32::Foundation::{HWND, LPARAM};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::WindowsAndMessaging::{EnumThreadWindows, GetClassNameW};
use windows_sys::core::BOOL;

/// The longest class name that Windows registers, in UTF-16 units, with its
/// terminating NUL.
const LONGEST_CLASS_NAME: usize = 257;

/// The top-level windows of this thread that share `window`'s class, `window`
/// among them. winit makes every window of an event loop of one class, and
/// the libraries of the tray icon and the shortcuts make theirs of their own.
pub(crate) fn windows_of_class(window: HWND) -> Vec<HWND> {
    let window_class_name = class_name(window);
    let mut thread_windows: Vec<HWND> = Vec::new();
    // SAFETY: the callback receives the vector, which outlives the call, as
    // its parameter, and is called only during it.
    unsafe {
        EnumThreadWindows(GetCurrentThreadId(), Some(collect_window), (&raw mut thread_windows) as LPARAM);
    }
    thread_windows.retain(|thread_window| class_name(*thread_window) == window_class_name);
    thread_windows
}

unsafe extern "system" fn collect_window(window: HWND, thread_windows: LPARAM) -> BOOL {
    // SAFETY: the vector that `windows_of_class` passes.
    let thread_windows = unsafe { &mut *(thread_windows as *mut Vec<HWND>) };
    thread_windows.push(window);
    1
}

/// The name of `window`'s class, empty if Windows cannot tell it.
fn class_name(window: HWND) -> Vec<u16> {
    let mut class_name = [0u16; LONGEST_CLASS_NAME];
    // SAFETY: a buffer of the length given.
    let length = unsafe { GetClassNameW(window, class_name.as_mut_ptr(), LONGEST_CLASS_NAME as i32) };
    class_name[..usize::try_from(length).unwrap_or(0)].to_vec()
}
