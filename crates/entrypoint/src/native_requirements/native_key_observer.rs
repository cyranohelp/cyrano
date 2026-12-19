//! The key observer of the system the desktop app runs on, where it has one.

use cyrano_ai_support_session::KeyObserver;

#[cfg(target_os = "linux")]
use cyrano_ui::DisplayServer;

#[cfg(target_os = "macos")]
pub(crate) fn native_key_observer() -> Option<Box<dyn KeyObserver>> {
    Some(Box::new(cyrano_coregraphics_key_observer::CoreGraphicsKeyObserver::new()))
}

#[cfg(target_os = "windows")]
pub(crate) fn native_key_observer() -> Option<Box<dyn KeyObserver>> {
    match cyrano_win32_key_observer::Win32KeyObserver::start() {
        Ok(key_observer) => Some(Box::new(key_observer)),
        Err(error) => {
            eprintln!("cyrano: {error}");
            None
        }
    }
}

/// On X11 only: under Wayland nothing shows an application the keys pressed
/// in another application's window, and XWayland shows only those of its own
/// windows. Without one, the desktop app takes every answer as it is, as it
/// does when the observer cannot connect.
#[cfg(target_os = "linux")]
pub(crate) fn native_key_observer() -> Option<Box<dyn KeyObserver>> {
    match DisplayServer::of_desktop_session() {
        DisplayServer::X11 => match cyrano_x11rb_key_observer::X11rbKeyObserver::connect() {
            Ok(key_observer) => Some(Box::new(key_observer)),
            Err(error) => {
                eprintln!("cyrano: {error}");
                None
            }
        },
        DisplayServer::Wayland => None,
    }
}
