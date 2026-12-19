use cyrano_theme::RAISED;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::Foundation::{COLORREF, HWND};
use windows_sys::Win32::Graphics::Dwm::{
    DWMWA_BORDER_COLOR, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute,
};

/// Has Windows 11 draw the frame of `window`, a window without a title bar,
/// as it draws its own windows': it rounds its corners, which clip the close
/// button in the top right one, and draws its border and its shadow, the
/// border in the canvas's colour. A window of eframe's cannot have
/// transparent corners there, which wgpu presents only through
/// DirectComposition, from a window that eframe does not make. Earlier
/// systems know neither attribute and keep the window square.
pub(crate) fn windows_11_frame(window: &impl HasWindowHandle) {
    let Ok(window_handle) = window.window_handle() else {
        return;
    };
    let RawWindowHandle::Win32(win32_window_handle) = window_handle.as_raw() else {
        return;
    };
    let window = win32_window_handle.hwnd.get() as HWND;
    let corner_preference = DWMWCP_ROUND;
    let border_colour: COLORREF = u32::from(RAISED.r()) | u32::from(RAISED.g()) << 8 | u32::from(RAISED.b()) << 16;
    // SAFETY: attributes of this process's window, each read from a value
    // of the size given, which outlives the call.
    unsafe {
        DwmSetWindowAttribute(
            window,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            (&raw const corner_preference).cast(),
            size_of_val(&corner_preference) as u32,
        );
        DwmSetWindowAttribute(
            window,
            DWMWA_BORDER_COLOR as u32,
            (&raw const border_colour).cast(),
            size_of_val(&border_colour) as u32,
        );
    }
}
