//! Screen casts of the primary display under Wayland, through the desktop
//! portal's screen cast portal and PipeWire: the screen capturer takes its
//! screenshots from them, and a remote support session its screen's video,
//! with one restore token, so that the user's choice in the portal's dialog
//! serves both.

#[cfg(target_os = "linux")]
mod cast_frame;
#[cfg(target_os = "linux")]
mod cursor_mode;
#[cfg(target_os = "linux")]
mod portal_request;
#[cfg(target_os = "linux")]
mod primary_display_geometry;
#[cfg(target_os = "linux")]
mod read_cast_stream;
#[cfg(target_os = "linux")]
mod restore_token_file;
#[cfg(target_os = "linux")]
mod screen_cast;
#[cfg(target_os = "linux")]
mod screen_cast_failure;
#[cfg(target_os = "linux")]
mod screen_cast_portal;

#[cfg(target_os = "linux")]
pub use cast_frame::CastFrame;
#[cfg(target_os = "linux")]
pub use cursor_mode::CursorMode;
#[cfg(target_os = "linux")]
pub use primary_display_geometry::PrimaryDisplayGeometry;
#[cfg(target_os = "linux")]
pub use screen_cast::ScreenCast;
#[cfg(target_os = "linux")]
pub use screen_cast_failure::ScreenCastFailure;
#[cfg(target_os = "linux")]
pub use screen_cast_portal::ScreenCastPortal;
