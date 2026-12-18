use std::collections::HashMap;
use std::time::Duration;

use zbus::{Connection, Variant};

/// The desktop app's app ID: the name of its `.desktop` file,
/// `assets/linux/cyrano.desktop`, which the `.deb` installs. The desktop
/// portal names an application in its dialogs after the `.desktop` file of
/// its app ID, and keeps what the user granted it under it, such as the
/// screen cast portal's choice of monitor.
pub const APP_ID: &str = "cyrano";

/// How long the portal may take to register a connection: the session bus
/// may first have to start it. zbus would wait forever.
const REGISTER_TIMEOUT: Duration = Duration::from_secs(10);

/// Registers `connection` with the desktop portal under [`APP_ID`], whatever
/// started the desktop app: the portal takes the app ID of an application
/// that is not sandboxed from its systemd scope, which only a start from its
/// `.desktop` file gives, as the applications menu and the autostart entry
/// do; started from a terminal it would have none, and the portal would
/// neither name it nor restore what the user granted it otherwise.
///
/// The host registry, `org.freedesktop.host.portal.Registry`, came with
/// xdg-desktop-portal 1.19.1. It registers only a connection on which the
/// portal has received no call yet, and only once it finds the app ID's
/// `.desktop` file and its command on the `PATH`, as the `.deb` installs
/// them.
pub fn register_app_id(connection: &Connection) -> Result<(), String> {
    let options: HashMap<&str, Variant> = HashMap::new();
    let body = (APP_ID, options);
    let registered = connection.call_method(
        Some("org.freedesktop.portal.Desktop"),
        "/org/freedesktop/portal/desktop",
        Some("org.freedesktop.host.portal.Registry"),
        "Register",
        &body,
    );
    let timed_out = async {
        async_io::Timer::after(REGISTER_TIMEOUT).await;
        None
    };
    zbus::block_on(futures_lite::future::or(async { Some(registered.await) }, timed_out))
        .ok_or_else(|| {
            format!("the desktop portal did not register a connection within {} s", REGISTER_TIMEOUT.as_secs())
        })?
        .map(|_| ())
        .map_err(|error| error.to_string())
}
