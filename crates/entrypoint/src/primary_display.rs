use cyrano_ai_support_session::RequirementError;
#[cfg(any(target_os = "macos", target_os = "linux"))]
use xcap::Monitor;

/// The DPI at which Windows scales nothing, 100% in its settings.
#[cfg(target_os = "windows")]
const UNSCALED_DPI: f64 = 96.0;

/// The size and scale of the primary display, which the demo's scripted
/// screenshots and targets take. Reading them needs no permission.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PrimaryDisplay {
    pub(crate) pixel_width: u32,
    pub(crate) pixel_height: u32,
    /// Pixels per point.
    pub(crate) scale_factor: f64,
}

impl PrimaryDisplay {
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn detect() -> Result<PrimaryDisplay, RequirementError> {
        let monitor = primary_monitor()?;
        #[cfg(target_os = "linux")]
        if let Some(primary_display) = PrimaryDisplay::of_gnome(&monitor.name().map_err(describe)?) {
            return Ok(primary_display);
        }
        let scale_factor = f64::from(monitor.scale_factor().map_err(describe)?);
        let width = f64::from(monitor.width().map_err(describe)?);
        let height = f64::from(monitor.height().map_err(describe)?);
        Ok(PrimaryDisplay {
            pixel_width: (width * scale_factor).round() as u32,
            pixel_height: (height * scale_factor).round() as u32,
            scale_factor,
        })
    }

    /// As the GDI screen capturer reads it: the monitor at the origin of the
    /// screen's coordinates, in its own pixels, and its DPI.
    #[cfg(target_os = "windows")]
    pub(crate) fn detect() -> Result<PrimaryDisplay, RequirementError> {
        use windows_sys::Win32::Foundation::{POINT, S_OK};
        use windows_sys::Win32::Graphics::Gdi::{
            GetMonitorInfoW, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint,
        };
        use windows_sys::Win32::UI::HiDpi::{
            DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForMonitor, MDT_EFFECTIVE_DPI,
            SetThreadDpiAwarenessContext,
        };

        // The monitor's rectangle and DPI, or what failed, the error read at
        // once, before restoring the context resets it.
        //
        // SAFETY: plain queries, which write into structures of the size that
        // they say.
        let read_primary_monitor = || unsafe {
            let primary_monitor = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
            let mut monitor_info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..MONITORINFO::default() };
            if GetMonitorInfoW(primary_monitor, &mut monitor_info) == 0 {
                return Err(format!("the primary display: {}", std::io::Error::last_os_error()));
            }
            let (mut dpi, mut vertical_dpi) = (0, 0);
            let dpi_result = GetDpiForMonitor(primary_monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut vertical_dpi);
            if dpi_result != S_OK {
                return Err(format!("the primary display's DPI: {}", std::io::Error::from_raw_os_error(dpi_result)));
            }
            Ok((monitor_info.rcMonitor, dpi))
        };
        // SAFETY: the thread is aware of each display's DPI for the queries
        // alone, so that they count in the displays' own pixels.
        let primary_monitor = unsafe {
            let previous_context = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let primary_monitor = read_primary_monitor();
            SetThreadDpiAwarenessContext(previous_context);
            primary_monitor
        };
        let (monitor_rect, dpi) = primary_monitor.map_err(RequirementError::new)?;
        Ok(PrimaryDisplay {
            pixel_width: (monitor_rect.right - monitor_rect.left) as u32,
            pixel_height: (monitor_rect.bottom - monitor_rect.top) as u32,
            scale_factor: f64::from(dpi) / UNSCALED_DPI,
        })
    }

    /// Under Wayland on GNOME, GNOME's display of `connector`, the name of
    /// XWayland's primary monitor: through XWayland, xcap measures the
    /// monitors in the X screen's pixels, which are not the display's own at
    /// a fractional scale.
    #[cfg(target_os = "linux")]
    fn of_gnome(connector: &str) -> Option<PrimaryDisplay> {
        if cyrano_ui::DisplayServer::of_desktop_session() != cyrano_ui::DisplayServer::Wayland {
            return None;
        }
        cyrano_ui::GnomeDisplay::read(connector)
            .inspect_err(|error| eprintln!("cyrano: the demo's screen is as large as xcap says: {error}"))
            .ok()
            .map(|gnome_display| PrimaryDisplay {
                pixel_width: gnome_display.pixel_width,
                pixel_height: gnome_display.pixel_height,
                scale_factor: gnome_display.scale,
            })
    }
}

/// The primary display's monitor, as xcap lists them: the one that the
/// system marks primary, or else the first. Under Wayland, XWayland's RandR
/// names it after its connector.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) fn primary_monitor() -> Result<Monitor, RequirementError> {
    let monitors = Monitor::all().map_err(describe)?;
    let primary_monitor = monitors.iter().find(|monitor| monitor.is_primary().unwrap_or(false)).cloned();
    primary_monitor.or_else(|| monitors.into_iter().next()).ok_or_else(|| RequirementError::new("there is no display"))
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) fn describe(error: xcap::XCapError) -> RequirementError {
    RequirementError::new(format!("the primary display: {error}"))
}

#[cfg(all(test, target_os = "linux"))]
mod tests_on_an_x_display {
    use x11rb::connection::Connection;

    use super::*;

    #[test]
    #[ignore = "needs an X display: scripts/display-tests.sh runs it under Xvfb"]
    fn the_primary_display_is_as_large_as_the_screen() {
        // Setup SUT
        let (connection, screen_number) = x11rb::connect(None).unwrap();
        let screen = &connection.setup().roots[screen_number];

        // Exercise
        let primary_display = PrimaryDisplay::detect();

        // Verify
        assert_eq!(
            primary_display,
            Ok(PrimaryDisplay {
                pixel_width: u32::from(screen.width_in_pixels),
                pixel_height: u32::from(screen.height_in_pixels),
                scale_factor: 1.0,
            })
        );
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests_on_the_macos_display {
    use std::ffi::c_void;

    use super::*;

    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGMainDisplayID() -> u32;
        fn CGDisplayCopyDisplayMode(display: u32) -> *mut c_void;
        fn CGDisplayModeGetWidth(mode: *const c_void) -> usize;
        fn CGDisplayModeGetPixelWidth(mode: *const c_void) -> usize;
        fn CGDisplayModeGetPixelHeight(mode: *const c_void) -> usize;
        fn CGDisplayModeRelease(mode: *mut c_void);
    }

    #[test]
    #[ignore = "needs the macOS display: scripts/display-tests.sh runs it"]
    fn the_primary_display_is_as_large_as_the_main_display_in_pixels() {
        // Exercise
        let primary_display = PrimaryDisplay::detect();

        // Verify
        // SAFETY: plain reads of the main display's current mode, which is
        // released once read.
        let (pixel_width, pixel_height, point_width) = unsafe {
            let mode = CGDisplayCopyDisplayMode(CGMainDisplayID());
            assert!(!mode.is_null(), "the main display has no mode");
            let sizes =
                (CGDisplayModeGetPixelWidth(mode), CGDisplayModeGetPixelHeight(mode), CGDisplayModeGetWidth(mode));
            CGDisplayModeRelease(mode);
            sizes
        };
        assert_eq!(
            primary_display,
            Ok(PrimaryDisplay {
                pixel_width: pixel_width as u32,
                pixel_height: pixel_height as u32,
                scale_factor: pixel_width as f64 / point_width as f64,
            })
        );
    }
}

#[cfg(all(test, target_os = "windows"))]
mod tests_on_the_windows_display {
    use windows_sys::Win32::Graphics::Gdi::{DEVMODEW, ENUM_CURRENT_SETTINGS, EnumDisplaySettingsW};
    use windows_sys::Win32::UI::HiDpi::{
        DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForSystem, SetThreadDpiAwarenessContext,
    };

    use super::*;

    #[test]
    #[ignore = "needs the Windows display of an interactive session: scripts/display-tests.sh runs it"]
    fn the_primary_display_is_as_large_as_its_display_mode() {
        // Exercise
        let primary_display = PrimaryDisplay::detect();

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
            primary_display,
            Ok(PrimaryDisplay {
                pixel_width: display_mode.dmPelsWidth,
                pixel_height: display_mode.dmPelsHeight,
                scale_factor: f64::from(system_dpi) / 96.0,
            })
        );
    }
}
