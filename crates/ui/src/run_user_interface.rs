use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender};

use cyrano_ai_support_session::{Command, PublishedState};

use crate::UserInterfaceConfiguration;

/// Opens the overlay, puts up the tray icon and registers the shortcuts, and
/// runs them until the user quits from the tray menu, or until
/// `configurations` ends; the panel shows with
/// each AI support session. The tray menu's settings item calls `open_settings`, and the
/// user interface runs on. Each configuration received from `configurations`
/// replaces the shortcuts and the language, with the tray icon staying. It must
/// run on the main thread.
///
/// Under Wayland the shortcuts go through the global shortcuts portal, on
/// `desktop_portal_connection`, the desktop app's connection registered with
/// the desktop portal under its app ID, which names it to the portal: without
/// one, there are no shortcuts. On X11 and macOS the user interface registers
/// them with the system itself, as on Windows.
pub fn run_user_interface(
    published_state: PublishedState,
    commands: Sender<Command>,
    user_interface_configuration: UserInterfaceConfiguration,
    configurations: Receiver<UserInterfaceConfiguration>,
    open_settings: Arc<dyn Fn() + Send + Sync>,
    #[cfg(target_os = "linux")] desktop_portal_connection: Option<zbus::Connection>,
) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    return crate::win32_host::run_win32_user_interface::run_win32_user_interface(
        published_state,
        commands,
        user_interface_configuration,
        configurations,
        open_settings,
    );
    #[cfg(target_os = "macos")]
    return crate::appkit::run_appkit_user_interface(
        published_state,
        commands,
        user_interface_configuration,
        configurations,
        open_settings,
    );
    #[cfg(target_os = "linux")]
    return crate::eframe_host::run_eframe_user_interface::run_eframe_user_interface(
        published_state,
        commands,
        user_interface_configuration,
        configurations,
        open_settings,
        desktop_portal_connection,
    );
}
