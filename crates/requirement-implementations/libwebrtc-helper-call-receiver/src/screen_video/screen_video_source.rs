#[cfg(target_os = "linux")]
use std::sync::Arc;

#[cfg(target_os = "linux")]
use cyrano_screen_cast::ScreenCastPortal;

/// Where the screen's video of remote support sessions comes from.
#[derive(Clone)]
pub enum ScreenVideoSource {
    /// libwebrtc's own desktop capturer: on X11 and macOS.
    LibwebrtcCapturer,
    /// The desktop app's own screen cast through the desktop portal, under
    /// Wayland: the one that the screen capturer casts with too, so that
    /// the user's choice in the portal's dialog, and its restore token,
    /// serve both.
    #[cfg(target_os = "linux")]
    ScreenCastPortal(Arc<ScreenCastPortal>),
}
