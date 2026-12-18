//! What the desktop app shows the desktop portal of itself, under Wayland:
//! the app ID under which it registers each of its connections to the
//! portal. The entrypoint registers the desktop app's connection with it,
//! and the tests against GNOME Shell theirs, so that they exercise the same
//! call; it depends on no workspace crate, so that both may take it.

#[cfg(target_os = "linux")]
mod register_app_id;

#[cfg(target_os = "linux")]
pub use register_app_id::{APP_ID, register_app_id};
