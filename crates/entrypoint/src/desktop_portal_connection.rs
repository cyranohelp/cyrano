//! The desktop app's connection to the desktop portal, under Wayland.

use std::sync::{Mutex, PoisonError};

use cyrano_ai_support_session::RequirementError;
use cyrano_desktop_portal::{APP_ID, register_app_id};
use zbus::Connection;

/// The connection, once made: the desktop portal knows a connection's app ID
/// from the first call it receives on it, so the desktop app keeps one.
static DESKTOP_PORTAL_CONNECTION: Mutex<Option<Connection>> = Mutex::new(None);

/// The session bus connection on which the desktop app calls the desktop
/// portal, made once and registered under the desktop app's app ID. Where
/// the registration fails, as before xdg-desktop-portal 1.19.1 or without the
/// installed `.desktop` file, the connection keeps the app ID of the systemd
/// scope, if any.
///
/// Every portal that the desktop app calls goes through it, so that all name
/// the desktop app alike.
pub(crate) fn desktop_portal_connection() -> Result<Connection, RequirementError> {
    let mut desktop_portal_connection = DESKTOP_PORTAL_CONNECTION.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(connection) = desktop_portal_connection.as_ref() {
        return Ok(connection.clone());
    }
    let connection = zbus::block_on(Connection::session())
        .map_err(|error| RequirementError::new(format!("the session bus: {error}")))?;
    match register_app_id(&connection) {
        Ok(()) => eprintln!("cyrano: the desktop portal knows the desktop app as {APP_ID}"),
        Err(error) => eprintln!(
            "cyrano: the desktop portal did not register the desktop app as {APP_ID}, and takes its app ID from its \
             systemd scope, if it has one: {error}"
        ),
    }
    *desktop_portal_connection = Some(connection.clone());
    Ok(connection)
}

/// The connection on which the user interface's shortcuts go through the
/// global shortcuts portal, under Wayland, where an application sees no key
/// pressed in another's window otherwise; none on X11, where the user
/// interface registers them with the X server itself. Without the session
/// bus, the desktop app has no shortcuts under Wayland: the tray menu still
/// starts everything.
pub(crate) fn user_interface_desktop_portal_connection() -> Option<Connection> {
    match cyrano_ui::DisplayServer::of_desktop_session() {
        cyrano_ui::DisplayServer::X11 => None,
        cyrano_ui::DisplayServer::Wayland => {
            desktop_portal_connection().inspect_err(|error| eprintln!("cyrano: the shortcuts: {error}")).ok()
        }
    }
}
