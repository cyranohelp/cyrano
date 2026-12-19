//! The pointer observer of the system the desktop app runs on, where it has
//! one.

use cyrano_ai_support_session::{PointerObserver, RequirementError};

#[cfg(target_os = "linux")]
use cyrano_ui::DisplayServer;

#[cfg(target_os = "macos")]
pub(crate) fn native_pointer_observer() -> Result<Option<Box<dyn PointerObserver>>, RequirementError> {
    Ok(Some(Box::new(cyrano_coregraphics_pointer_observer::CoreGraphicsPointerObserver::new())))
}

/// Windows hides the buttons from the desktop app while a program run as an
/// administrator is in front: the observer's polls then fail, and click
/// steps end with the next button.
#[cfg(target_os = "windows")]
pub(crate) fn native_pointer_observer() -> Result<Option<Box<dyn PointerObserver>>, RequirementError> {
    Ok(Some(Box::new(cyrano_win32_pointer_observer::Win32PointerObserver::start()?)))
}

#[cfg(target_os = "linux")]
pub(crate) fn native_pointer_observer() -> Result<Option<Box<dyn PointerObserver>>, RequirementError> {
    match DisplayServer::of_desktop_session() {
        DisplayServer::X11 => Ok(Some(Box::new(cyrano_x11rb_pointer_observer::X11rbPointerObserver::connect()?))),
        DisplayServer::Wayland => Ok(wayland_pointer_observer()),
    }
}

/// Under Wayland no standard interface shows an application the pointer while
/// it is over another application's window: through XWayland,
/// `XQueryPointer` keeps the last position it had over an X window, with no
/// buttons. On GNOME, Cyrano's GNOME Shell extension shows it; elsewhere, or
/// where GNOME Shell does not run the extension, or the user disabled it,
/// the desktop app has no pointer observer, and a click step ends with the
/// next button. The choice holds until the requirements are made again: an
/// extension that stops answering meanwhile leaves click steps with neither a
/// click seen nor the next button (see `GnomeShellPointerObserver`).
#[cfg(target_os = "linux")]
fn wayland_pointer_observer() -> Option<Box<dyn PointerObserver>> {
    let current_desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    if !runs_gnome(&current_desktop) {
        eprintln!(
            "cyrano: no pointer observer: under Wayland the desktop app reads the pointer only on GNOME, and the \
             desktop is {current_desktop:?}; click steps end with the next button"
        );
        return None;
    }
    match cyrano_gnome_shell_pointer_observer::GnomeShellPointerObserver::connect() {
        Ok(pointer_observer) => {
            eprintln!("cyrano: the pointer observer reads the pointer from Cyrano's GNOME Shell extension");
            Some(Box::new(pointer_observer))
        }
        Err(error) => {
            eprintln!("cyrano: no pointer observer: {error}; click steps end with the next button");
            None
        }
    }
}

/// Whether `current_desktop`, the desktop session's `XDG_CURRENT_DESKTOP`,
/// names GNOME, alone or after the distribution's own name, as Ubuntu's
/// `ubuntu:GNOME`. Only GNOME is worth waiting for: GNOME Shell may still be
/// starting.
#[cfg(any(target_os = "linux", test))]
fn runs_gnome(current_desktop: &str) -> bool {
    current_desktop.split(':').any(|desktop| desktop == "GNOME")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ubuntus_desktop_runs_gnome() {
        // Exercise and verify
        assert!(runs_gnome("ubuntu:GNOME"));
    }

    #[test]
    fn gnome_alone_runs_gnome() {
        // Exercise and verify
        assert!(runs_gnome("GNOME"));
    }

    #[test]
    fn kdes_desktop_does_not_run_gnome() {
        // Exercise and verify
        assert!(!runs_gnome("KDE"));
    }

    #[test]
    fn a_desktop_named_after_gnome_does_not_run_gnome() {
        // Exercise and verify
        assert!(!runs_gnome("GNOME-Flashback"));
    }

    #[test]
    fn no_desktop_does_not_run_gnome() {
        // Exercise and verify
        assert!(!runs_gnome(""));
    }
}
