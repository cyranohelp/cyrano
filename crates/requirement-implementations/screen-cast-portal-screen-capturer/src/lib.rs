#[cfg(target_os = "linux")]
mod screen_cast_portal_screen_capturer;

#[cfg(target_os = "linux")]
pub use screen_cast_portal_screen_capturer::ScreenCastPortalScreenCapturer;
