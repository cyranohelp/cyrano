use eframe::egui::{Rect, pos2};
use windows_sys::Win32::Foundation::{POINT, S_OK};
use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint};
use windows_sys::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForMonitor, MDT_EFFECTIVE_DPI, SetThreadDpiAwarenessContext,
};

/// The DPI at which a point is a pixel.
const UNSCALED_DPI: f32 = 96.0;

/// The primary display's work area, without the taskbar, in points at its
/// scale, or `None` when Windows cannot tell.
pub(crate) fn primary_work_area() -> Option<Rect> {
    // SAFETY: plain queries, which write into structures of the size that
    // they say.
    let read_primary_work_area = || unsafe {
        let primary_monitor = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        let mut monitor_info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..MONITORINFO::default() };
        if GetMonitorInfoW(primary_monitor, &mut monitor_info) == 0 {
            return None;
        }
        let (mut dpi, mut vertical_dpi) = (0, 0);
        if GetDpiForMonitor(primary_monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut vertical_dpi) != S_OK {
            return None;
        }
        Some((monitor_info.rcWork, dpi))
    };
    // SAFETY: the thread is aware of each display's DPI for the queries
    // alone, so that they count in the display's own pixels, as the
    // executable's manifest makes the whole process, but not a test's.
    let (work_area, dpi) = unsafe {
        let previous_context = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let primary_work_area = read_primary_work_area();
        SetThreadDpiAwarenessContext(previous_context);
        primary_work_area
    }?;
    let points_per_pixel = UNSCALED_DPI / dpi as f32;
    Some(Rect::from_min_max(
        pos2(work_area.left as f32, work_area.top as f32) * points_per_pixel,
        pos2(work_area.right as f32, work_area.bottom as f32) * points_per_pixel,
    ))
}

#[cfg(test)]
mod tests_on_the_windows_display {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::HiDpi::GetDpiForSystem;
    use windows_sys::Win32::UI::WindowsAndMessaging::{SPI_GETWORKAREA, SystemParametersInfoW};

    use super::*;

    #[test]
    #[ignore = "needs the display of an interactive session: scripts/display-tests.sh runs it"]
    fn the_primary_work_area_is_the_one_that_windows_gives_at_the_displays_scale() {
        // Setup SUT
        let mut work_area = RECT::default();
        // SAFETY: the work area that Windows writes into the rectangle, in
        // pixels for a thread aware of each display's DPI, at its DPI.
        let dpi = unsafe {
            let previous_context = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            SystemParametersInfoW(SPI_GETWORKAREA, 0, (&raw mut work_area).cast(), 0);
            let dpi = GetDpiForSystem();
            SetThreadDpiAwarenessContext(previous_context);
            dpi
        };

        // Exercise
        let primary_work_area = primary_work_area().unwrap();

        // Verify
        let scale = dpi as f32 / UNSCALED_DPI;
        assert_eq!((primary_work_area.min * scale).round(), pos2(work_area.left as f32, work_area.top as f32));
        assert_eq!((primary_work_area.max * scale).round(), pos2(work_area.right as f32, work_area.bottom as f32));
    }
}
