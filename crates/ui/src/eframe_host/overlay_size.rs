use eframe::egui::{Vec2, vec2};

use crate::DisplayServer;

/// The overlay's size, in points, over a primary display of
/// `primary_display_size` under `display_server`: the display's, but under Wayland one of the
/// display's logical pixels taller: `root_pixels_per_logical_pixel` of
/// the root window's pixels, rounded, since a scale in physical pixels
/// may make it fractional.
///
/// Mutter takes an override-redirect window whose frame rectangle equals
/// its monitor's for a full-screen one (`meta_window_is_monitor_sized`,
/// which `check_fullscreen_func` asks of the topmost override-redirect
/// window),
/// and GNOME Shell then hides its top bar on that monitor, with the clock,
/// the system menu and the tray icon, as long as the overlay is there.
/// Mutter measures the window in the units of its stage, logical pixels,
/// into which it turns an X window's size rounded up
/// (`meta_window_xwayland_protocol_to_stage_size`): where one spans two of
/// XWayland's pixels, as at scales of 1.5 and 2, a window one of
/// XWayland's pixels shorter or taller than its monitor still equals it,
/// or is stretched by Mutter to the next logical pixel, and the last row
/// of the display is no longer the overlay's. Taller, not shorter, so
/// that the overlay still covers the whole display; the logical pixel
/// below it falls on any monitor below the primary display, where the
/// overlay paints nothing but takes clicks while it catches them.
pub(crate) fn overlay_size(
    display_server: DisplayServer,
    primary_display_size: Vec2,
    root_pixels_per_logical_pixel: f32,
    native_pixels_per_point: f32,
) -> Vec2 {
    match display_server {
        DisplayServer::X11 => primary_display_size,
        DisplayServer::Wayland => {
            primary_display_size + vec2(0.0, root_pixels_per_logical_pixel.round() / native_pixels_per_point)
        }
    }
}
