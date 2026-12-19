//! The screen capture of the system the desktop app runs on, for the AI
//! support session's screenshots and the screen's video of remote support
//! sessions, chosen on Linux by the display server.

use cyrano_ai_support_session::{RequirementError, ScreenCapturer};
use cyrano_configuration::ConfigurationDirectory;
use cyrano_libwebrtc_helper_call_receiver::ScreenVideoSource;

/// The screen capturer, and where the screen's video comes from.
pub(crate) struct NativeScreenCapture {
    pub(crate) screen_capturer: Box<dyn ScreenCapturer>,
    pub(crate) screen_video_source: ScreenVideoSource,
}

impl NativeScreenCapture {
    /// ScreenCaptureKit leaves the desktop app's windows out of its
    /// screenshots, so the desktop app need not hide to capture. The video
    /// comes from libwebrtc's own capturer.
    #[cfg(target_os = "macos")]
    pub(crate) fn of_this_system(
        _configuration_directory: &ConfigurationDirectory,
    ) -> Result<NativeScreenCapture, RequirementError> {
        Ok(NativeScreenCapture {
            screen_capturer: Box::new(cyrano_screencapturekit_screen_capturer::ScreenCaptureKitScreenCapturer::new()),
            screen_video_source: ScreenVideoSource::LibwebrtcCapturer,
        })
    }

    /// GDI leaves out the desktop app's windows, which exclude themselves
    /// from screen captures, so the desktop app need not hide to capture.
    /// libwebrtc's capturer gives the helper the screen with them.
    #[cfg(target_os = "windows")]
    pub(crate) fn of_this_system(
        _configuration_directory: &ConfigurationDirectory,
    ) -> Result<NativeScreenCapture, RequirementError> {
        Ok(NativeScreenCapture {
            screen_capturer: Box::new(cyrano_gdi_screen_capturer::GdiScreenCapturer::new()),
            screen_video_source: ScreenVideoSource::LibwebrtcCapturer,
        })
    }

    /// Neither X11 nor a screen cast can leave a window out of a capture:
    /// the AI support session hides the desktop app first. On X11, xcap
    /// captures the screen, and libwebrtc's own capturer the video. Under
    /// Wayland, xcap would go through the screenshot portal, which flashes
    /// the screen, plays a sound and writes a file at every capture: the
    /// screen cast portal casts the screen instead, for the screenshots and
    /// the video alike, and keeps the user's choice in the configuration
    /// directory. It checks each cast against the primary display as GNOME
    /// places it, which only GNOME says: elsewhere under Wayland every
    /// capture fails, as the desktop app supports no other desktop there.
    #[cfg(target_os = "linux")]
    pub(crate) fn of_this_system(
        configuration_directory: &ConfigurationDirectory,
    ) -> Result<NativeScreenCapture, RequirementError> {
        use std::sync::Arc;

        use cyrano_screen_cast_portal_screen_capturer::ScreenCastPortalScreenCapturer;
        use cyrano_ui::DisplayServer;

        use crate::native_requirements::gnome_screen_cast_portal::gnome_screen_cast_portal;

        match DisplayServer::of_desktop_session() {
            DisplayServer::X11 => Ok(NativeScreenCapture {
                screen_capturer: Box::new(cyrano_xcap_screen_capturer::XcapScreenCapturer::new()),
                screen_video_source: ScreenVideoSource::LibwebrtcCapturer,
            }),
            DisplayServer::Wayland => {
                let screen_cast_portal = Arc::new(gnome_screen_cast_portal(configuration_directory)?);
                Ok(NativeScreenCapture {
                    screen_capturer: Box::new(ScreenCastPortalScreenCapturer::new(Arc::clone(&screen_cast_portal))),
                    screen_video_source: ScreenVideoSource::ScreenCastPortal(screen_cast_portal),
                })
            }
        }
    }
}
