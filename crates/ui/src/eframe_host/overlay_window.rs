use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use x11rb::protocol::xproto::Window;

/// The overlay's window, of `frame`, the root viewport's.
pub(crate) fn overlay_window(frame: &eframe::Frame) -> Result<Window, String> {
    #[expect(clippy::wildcard_enum_match_arm, reason = "raw-window-handle's handles; eframe's windows are X11's")]
    match frame.window_handle().map_err(describe)?.as_raw() {
        RawWindowHandle::Xlib(xlib_handle) => u32::try_from(xlib_handle.window).map_err(describe),
        RawWindowHandle::Xcb(xcb_handle) => Ok(xcb_handle.window.get()),
        other_handle => Err(format!("the overlay is not an X11 window: {other_handle:?}")),
    }
}

fn describe(error: impl std::fmt::Display) -> String {
    error.to_string()
}
