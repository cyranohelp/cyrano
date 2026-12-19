//! The requirement implementations of the system the desktop app runs on,
//! chosen on Linux by the display server.

#[cfg(target_os = "linux")]
pub(crate) mod gnome_primary_display_geometry;
#[cfg(target_os = "linux")]
pub(crate) mod gnome_screen_cast_portal;
pub(crate) mod native_key_observer;
pub(crate) mod native_pointer_observer;
pub(crate) mod native_screen_capture;
pub(crate) mod native_update_installer;
