//! The permissions of the system the desktop app runs on, which the settings
//! window shows and asks for.

use std::path::Path;
use std::sync::Arc;

use cyrano_settings::{MicrophonePermission, Permissions, PortalPermissions};

use crate::real_requirements::microphone_scripted;

/// `screen_recording_denied_to_desktop_app` says that the desktop app that opened the
/// settings window may not record the screen, whatever the window's own
/// process is told.
#[cfg(target_os = "macos")]
pub(crate) fn native_permissions(screen_recording_denied_to_desktop_app: bool) -> Option<Arc<dyn Permissions>> {
    Some(Arc::new(crate::window_capabilities::macos_permissions::MacosPermissions {
        screen_recording_denied_to_desktop_app,
    }))
}

/// Windows asks a permission for the microphone alone, which the user grants
/// in its Settings.
#[cfg(target_os = "windows")]
pub(crate) fn native_permissions(_screen_recording_denied_to_desktop_app: bool) -> Option<Arc<dyn Permissions>> {
    Some(Arc::new(crate::window_capabilities::windows_permissions::WindowsPermissions))
}

/// Linux asks no permission for the microphone, nor X11 for the screen.
/// Under Wayland the desktop portal asks for the screen and the shortcuts in
/// its own dialogs, which the setup wizard brings up on a page of its own:
/// the permissions page does not show them.
#[cfg(target_os = "linux")]
pub(crate) fn native_permissions(_screen_recording_denied_to_desktop_app: bool) -> Option<Arc<dyn Permissions>> {
    None
}

/// Under Wayland, the desktop portal's dialogs, which the setup wizard brings
/// up for the desktop app under `home`; none on X11.
#[cfg(target_os = "linux")]
pub(crate) fn native_portal_permissions(home: &Path) -> Option<Arc<dyn PortalPermissions>> {
    match cyrano_ui::DisplayServer::of_desktop_session() {
        cyrano_ui::DisplayServer::X11 => None,
        cyrano_ui::DisplayServer::Wayland => {
            Some(Arc::new(crate::window_capabilities::desktop_portal_permissions::DesktopPortalPermissions {
                home: home.to_path_buf(),
            }))
        }
    }
}

/// macOS and Windows ask through their own permissions.
#[cfg(any(target_os = "macos", target_os = "windows"))]
pub(crate) fn native_portal_permissions(_home: &Path) -> Option<Arc<dyn PortalPermissions>> {
    None
}

/// Whether this process may record the screen, as the system told it when
/// it started.
#[cfg(target_os = "macos")]
pub(crate) fn screen_recording_granted() -> bool {
    objc2_core_graphics::CGPreflightScreenCaptureAccess()
}

/// X11 and Windows let every process record the screen, and under Wayland
/// the screen cast portal asks at the cast itself: no process waits for a
/// restart.
#[cfg(any(target_os = "linux", target_os = "windows"))]
pub(crate) fn screen_recording_granted() -> bool {
    true
}

/// Whether the system has yet to grant the desktop app a permission that it
/// needs: not the microphone's when the scripted one replaces it, as in the
/// smoke test of the installed desktop app.
pub(crate) fn permission_missing() -> bool {
    native_permissions(false).is_some_and(|permissions| {
        let microphone_missing = !microphone_scripted() && permissions.microphone() != MicrophonePermission::Granted;
        microphone_missing || permissions.screen_recording() == Some(false)
    })
}
