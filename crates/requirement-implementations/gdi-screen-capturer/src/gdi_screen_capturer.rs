//! Captures the primary display with GDI, from the screen's device context,
//! which needs no permission. On other systems this crate has nothing to
//! offer and is never selected.

use cyrano_ai_support_session::{RequirementError, ScreenCapturer, Screenshot};

/// Captures the primary display on Windows.
#[derive(Default)]
pub struct GdiScreenCapturer;

impl GdiScreenCapturer {
    pub fn new() -> Self {
        GdiScreenCapturer
    }
}

impl ScreenCapturer for GdiScreenCapturer {
    fn capture(&self) -> Result<Screenshot, RequirementError> {
        platform::capture()
    }

    /// GDI leaves out every window that excludes itself from screen
    /// captures, as the desktop app's do (`WDA_EXCLUDEFROMCAPTURE`).
    fn shows_desktop_app(&self) -> bool {
        false
    }
}

#[cfg(target_os = "windows")]
mod platform {
    use cyrano_ai_support_session::{RequirementError, Screenshot};
    use windows_sys::Win32::Foundation::{POINT, S_OK};
    use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint};
    use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};

    use crate::per_monitor_dpi_awareness::PerMonitorDpiAwareness;
    use crate::screen_bitmap::ScreenBitmap;

    /// The DPI at which Windows scales nothing, 100% in its settings: a
    /// point of a program that knows nothing of DPI.
    const UNSCALED_DPI: f64 = 96.0;

    pub(super) fn capture() -> Result<Screenshot, RequirementError> {
        let _per_monitor_dpi_awareness = PerMonitorDpiAwareness::enter();
        // The primary display's top-left corner is the origin of the screen's
        // coordinates, as of the pointer's.
        // SAFETY: a plain query, which falls back on the primary display.
        let primary_monitor = unsafe { MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY) };
        let mut monitor_info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..MONITORINFO::default() };
        // SAFETY: the structure is the size that its first field says.
        if unsafe { GetMonitorInfoW(primary_monitor, &mut monitor_info) } == 0 {
            return Err(RequirementError::new(format!(
                "screen capture: the primary display: {}",
                std::io::Error::last_os_error()
            )));
        }
        let (mut dpi, mut vertical_dpi) = (0, 0);
        // SAFETY: plain writes of the monitor's DPI.
        let dpi_result = unsafe { GetDpiForMonitor(primary_monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut vertical_dpi) };
        if dpi_result != S_OK {
            return Err(RequirementError::new(format!(
                "screen capture: the primary display's DPI: {}",
                std::io::Error::from_raw_os_error(dpi_result)
            )));
        }
        let screen_bitmap = ScreenBitmap::capture(monitor_info.rcMonitor)?;
        Ok(Screenshot {
            width: screen_bitmap.width,
            height: screen_bitmap.height,
            rgba: screen_bitmap.rgba.into(),
            scale_factor: f64::from(dpi) / UNSCALED_DPI,
        })
    }
}

#[cfg(not(target_os = "windows"))]
mod platform {
    use cyrano_ai_support_session::{RequirementError, Screenshot};

    pub(super) fn capture() -> Result<Screenshot, RequirementError> {
        Err(RequirementError::new("GDI is only on Windows"))
    }
}
