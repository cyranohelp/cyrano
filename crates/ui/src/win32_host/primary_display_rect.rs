use eframe::egui::{Rect, pos2};
use windows_sys::Win32::Foundation::POINT;
use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint};

/// The primary display's rectangle in the screen's pixels, Windows's primary
/// monitor, whose top-left corner is the origin of the screen's coordinates,
/// as of the screenshot's and the pointer's. Read now: the user may change
/// the displays or their scale while the desktop app runs. The pixels are
/// the display's own, since winit makes the process aware of each display's
/// DPI as its event loop starts.
pub(crate) fn primary_display_rect() -> Result<Rect, String> {
    // SAFETY: a plain query, which falls back on the primary monitor.
    let primary_monitor = unsafe { MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY) };
    let mut monitor_info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..MONITORINFO::default() };
    // SAFETY: the structure is the size that its first field says.
    if unsafe { GetMonitorInfoW(primary_monitor, &mut monitor_info) } == 0 {
        return Err(format!("the primary display: {}", std::io::Error::last_os_error()));
    }
    let monitor_rect = monitor_info.rcMonitor;
    Ok(Rect::from_min_max(
        pos2(monitor_rect.left as f32, monitor_rect.top as f32),
        pos2(monitor_rect.right as f32, monitor_rect.bottom as f32),
    ))
}
