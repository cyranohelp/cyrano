use std::thread;
use std::time::{Duration, Instant};

use cyrano_ai_support_session::{PixelPoint, PointerObserver, PointerSnapshot, RequirementError};
use zbus::Connection;
use zbus::connection::Builder;

use crate::extension_state::ExtensionState;
use crate::gnome_shell_extension::GnomeShellExtension;

/// The UUID of Cyrano's GNOME Shell extension, the name of its directory,
/// which `metadata.json` gives.
const EXTENSION_UUID: &str = "cyrano@cyrano.help";
/// The names under which the extension answers on the session bus, which
/// `extension.js` defines too: the tests compare them.
const EXTENSION_BUS_NAME: &str = "help.cyrano.GnomeShellExtension";
const EXTENSION_OBJECT_PATH: &str = "/help/cyrano/GnomeShellExtension";
const POINTER_INTERFACE: &str = "help.cyrano.GnomeShellExtension.Pointer";

/// How long a call may take before it is given up: the AI support session
/// polls the pointer every 15 ms, and a call that GNOME Shell does not answer
/// must not hold it up for longer than a few of them. A call takes about 2 ms.
const CALL_TIMEOUT: Duration = Duration::from_millis(100);
/// How long the desktop app waits at most for the extension to answer: it may
/// start with the desktop session, while GNOME Shell is still loading its extensions,
/// one after another, which takes longer on a slow disk or with many of them.
const START_LIMIT: Duration = Duration::from_secs(10);
/// How long GNOME Shell may take to find the extension once it answers: it
/// starts answering before it has loaded every extension.
const DISCOVERY_LIMIT: Duration = Duration::from_secs(2);
const RETRY_INTERVAL: Duration = Duration::from_millis(100);
/// The name that GNOME Shell owns on the session bus.
const GNOME_SHELL_BUS_NAME: &str = "org.gnome.Shell";

/// Reads the pointer from Cyrano's GNOME Shell extension, under Wayland, where
/// nothing else shows an application the pointer over another application's
/// window. The extension gives the position in the primary display's pixels,
/// from its top-left corner, like the screenshot's, whatever the displays'
/// scales. GNOME Shell sees the buttons over every window; a poll fails when
/// the extension does not answer.
///
/// Every poll is a call into GNOME Shell's main loop, as every poll of the X11
/// pointer observer is a round trip to the X server. Measured on a virtual
/// machine of two cores, GNOME 50 rendering in software, a call took 2
/// ms (5 ms at the 99th percentile), and GNOME Shell spent some 6% of a core
/// on them while the AI support session waited for a click, polling every 15
/// ms, and nothing at other times. No event tells an extension of a click on
/// another application's window: the extension could only poll the pointer in
/// GNOME Shell's main loop itself, and signal its changes, which measured 1.5%
/// of a core while the pointer stands still and 4% while it moves, for a
/// protocol to start and stop that polling.
///
/// If the extension stops answering while the desktop app runs, as when the
/// user disables it in the Extensions app, every poll fails: once they have
/// failed for a second, a click step ends with the next button, as where the
/// desktop app has no pointer observer, until the desktop app connects
/// again, at its next start or when the settings window closes.
pub struct GnomeShellPointerObserver {
    connection: Connection,
}

impl GnomeShellPointerObserver {
    /// Connects to the extension on the session bus. GNOME Shell must have
    /// found it at the login: if it is not enabled, the desktop app enables
    /// it, as the user would in the Extensions app, unless the user disabled
    /// it there. Waits while GNOME Shell loads its extensions, and fails,
    /// saying why, if the extension does not answer.
    ///
    /// The desktop app's start waits for it, before its tray icon and windows
    /// show: usually for one call, a few milliseconds; for a tenth of a second
    /// or so where it enables the extension; and, when it starts with the
    /// desktop session, until GNOME Shell has loaded the extension, at most
    /// [`START_LIMIT`]. A configuration reloaded after the settings window
    /// closes waits the same, on a thread of its own.
    pub fn connect() -> Result<GnomeShellPointerObserver, RequirementError> {
        let connection = zbus::block_on(Builder::session().method_timeout(CALL_TIMEOUT).build())
            .map_err(|error| RequirementError::new(format!("the session bus: {error}")))?;
        let pointer_observer = GnomeShellPointerObserver { connection };
        pointer_observer.check_gnome_shell_runs()?;
        pointer_observer.wait_for_extension()?;
        Ok(pointer_observer)
    }

    /// Fails at once where GNOME Shell does not run, as under a desktop that
    /// names GNOME beside its own, such as Budgie's `Budgie:GNOME`. GNOME
    /// Shell owns its name on the session bus as it starts, before it loads
    /// its extensions, and gnome-session starts the desktop app with the other
    /// applications of the login only once GNOME Shell has said it is ready,
    /// so no wait is needed for the name.
    fn check_gnome_shell_runs(&self) -> Result<(), RequirementError> {
        let gnome_shell_runs: bool = zbus::block_on(self.connection.call_method(
            Some("org.freedesktop.DBus"),
            "/org/freedesktop/DBus",
            Some("org.freedesktop.DBus"),
            "NameHasOwner",
            &(GNOME_SHELL_BUS_NAME,),
        ))
        .and_then(|reply| reply.body().deserialize())
        .map_err(|error| RequirementError::new(format!("the session bus: {error}")))?;
        if !gnome_shell_runs {
            return Err(RequirementError::new(format!(
                "GNOME Shell does not run: nothing owns {GNOME_SHELL_BUS_NAME} on the session bus"
            )));
        }
        Ok(())
    }

    fn wait_for_extension(&self) -> Result<(), RequirementError> {
        let extension = GnomeShellExtension { connection: &self.connection, uuid: EXTENSION_UUID };
        let started_at = Instant::now();
        let mut uninstalled_since = None;
        let mut enabled = false;
        loop {
            if self.pointer().is_ok() {
                return Ok(());
            }
            let reason = match extension.state() {
                Ok(Some(ExtensionState::Uninstalled)) => {
                    let uninstalled_since = *uninstalled_since.get_or_insert_with(Instant::now);
                    if uninstalled_since.elapsed() >= DISCOVERY_LIMIT {
                        return Err(RequirementError::new(
                            "GNOME Shell does not know Cyrano's extension: it finds an extension installed \
                             after the login only at the next login",
                        ));
                    }
                    "GNOME Shell has not found Cyrano's extension".to_string()
                }
                Ok(Some(ExtensionState::Inactive | ExtensionState::Initialized)) => {
                    match enabling(extension.user_extensions_enabled(), extension.disabled_by_the_user()) {
                        Enabling::Allowed => {
                            if !enabled && extension.enable().unwrap_or(false) {
                                enabled = true;
                                eprintln!("cyrano: Cyrano's extension was not enabled: the desktop app enabled it");
                            }
                            "Cyrano's extension is not enabled".to_string()
                        }
                        Enabling::Undecided(reason) => reason,
                        Enabling::Refused(reason) => return Err(RequirementError::new(reason)),
                    }
                }
                Ok(Some(ExtensionState::OutOfDate)) => {
                    let shell_version = extension.shell_version().unwrap_or_else(|error| error.to_string());
                    return Err(RequirementError::new(format!(
                        "Cyrano's extension is not made for GNOME Shell {shell_version}"
                    )));
                }
                Ok(Some(ExtensionState::Error)) => {
                    let errors = extension.errors().map_or_else(|error| error.to_string(), |errors| errors.join("; "));
                    return Err(RequirementError::new(format!("Cyrano's extension failed in GNOME Shell: {errors}")));
                }
                Ok(Some(
                    ExtensionState::Active
                    | ExtensionState::Activating
                    | ExtensionState::Deactivating
                    | ExtensionState::Downloading,
                )) => "Cyrano's extension does not answer".to_string(),
                Ok(None) => "GNOME Shell is still loading Cyrano's extension, or has it in a state that the desktop \
                     app does not know"
                    .to_string(),
                Err(error) => format!("GNOME Shell does not answer: {error}"),
            };
            if started_at.elapsed() >= START_LIMIT {
                return Err(RequirementError::new(reason));
            }
            thread::sleep(RETRY_INTERVAL);
        }
    }
}

/// Whether the desktop app may enable an extension that GNOME Shell has not
/// enabled.
#[derive(Debug, PartialEq)]
enum Enabling {
    Allowed,
    /// Not yet known, asked again at the next try, with the reason.
    Undecided(String),
    /// Never, for the reason given.
    Refused(String),
}

/// Whether the desktop app may enable the extension, from whether GNOME Shell
/// runs the user's extensions, which the user may disable all at once in the
/// Extensions app, and whether the user disabled this one. Neither choice of
/// the user is undone, and the extension is never enabled while either is
/// unknown.
fn enabling(user_extensions_enabled: zbus::Result<bool>, disabled_by_the_user: Result<bool, String>) -> Enabling {
    match user_extensions_enabled {
        Ok(true) => {}
        Ok(false) => {
            return Enabling::Refused("GNOME Shell has its extensions disabled, in the Extensions app".to_string());
        }
        // A call to GNOME Shell may time out while it starts or is busy: the
        // next try asks again.
        Err(error) => {
            return Enabling::Undecided(format!(
                "whether GNOME Shell has its extensions enabled cannot be read yet: {error}"
            ));
        }
    }
    match disabled_by_the_user {
        Ok(false) => Enabling::Allowed,
        Ok(true) => Enabling::Refused("the user disabled Cyrano's extension, in the Extensions app".to_string()),
        // gsettings fails only where it, or GNOME Shell's settings, are
        // missing, which another try does not change.
        Err(error) => {
            Enabling::Refused(format!("whether the user disabled Cyrano's extension cannot be read: {error}"))
        }
    }
}

impl PointerObserver for GnomeShellPointerObserver {
    fn pointer(&self) -> Result<PointerSnapshot, RequirementError> {
        let (x, y, primary_button_down, other_button_down): (f64, f64, bool, bool) =
            zbus::block_on(self.connection.call_method(
                Some(EXTENSION_BUS_NAME),
                EXTENSION_OBJECT_PATH,
                Some(POINTER_INTERFACE),
                "GetPointer",
                &(),
            ))
            .and_then(|reply| reply.body().deserialize())
            .map_err(|error| RequirementError::new(format!("Cyrano's GNOME Shell extension: {error}")))?;
        // GNOME Shell keeps no press counts.
        Ok(PointerSnapshot {
            position: PixelPoint { x, y },
            primary_button_down,
            other_button_down,
            press_counts: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXTENSION_SCRIPT: &str = include_str!("../gnome-shell-extension/extension.js");
    const EXTENSION_METADATA: &str = include_str!("../gnome-shell-extension/metadata.json");

    #[test]
    fn the_extension_owns_the_bus_name_that_the_pointer_observer_calls() {
        // Exercise and verify
        assert!(EXTENSION_SCRIPT.contains(&format!("const BUS_NAME = \"{EXTENSION_BUS_NAME}\";")));
    }

    #[test]
    fn the_extension_exports_the_object_path_that_the_pointer_observer_calls() {
        // Exercise and verify
        assert!(EXTENSION_SCRIPT.contains(&format!("const OBJECT_PATH = \"{EXTENSION_OBJECT_PATH}\";")));
    }

    #[test]
    fn the_extension_exports_the_interface_that_the_pointer_observer_calls() {
        // Exercise and verify
        assert!(EXTENSION_SCRIPT.contains(&format!("<interface name=\"{POINTER_INTERFACE}\">")));
    }

    #[test]
    fn the_extension_has_the_uuid_that_the_pointer_observer_asks_gnome_shell_about() {
        // Exercise and verify
        assert!(EXTENSION_METADATA.contains(&format!("\"uuid\": \"{EXTENSION_UUID}\"")));
    }

    #[test]
    fn an_extension_may_be_enabled_where_neither_the_extensions_nor_it_are_disabled() {
        // Exercise
        let enabling = enabling(Ok(true), Ok(false));

        // Verify
        assert_eq!(enabling, Enabling::Allowed);
    }

    #[test]
    fn an_extension_is_never_enabled_where_the_user_disabled_every_extension() {
        // Exercise
        let enabling = enabling(Ok(false), Ok(false));

        // Verify
        assert!(matches!(enabling, Enabling::Refused(_)));
    }

    #[test]
    fn an_extension_is_never_enabled_where_the_user_disabled_it() {
        // Exercise
        let enabling = enabling(Ok(true), Ok(true));

        // Verify
        assert!(matches!(enabling, Enabling::Refused(_)));
    }

    #[test]
    fn an_extension_is_not_enabled_yet_where_gnome_shell_does_not_say_whether_it_runs_extensions() {
        // Exercise
        let enabling = enabling(Err(zbus::Error::Failure("timed out".to_string())), Ok(false));

        // Verify
        assert!(matches!(enabling, Enabling::Undecided(_)));
    }

    #[test]
    fn an_extension_is_never_enabled_where_whether_the_user_disabled_it_cannot_be_read() {
        // Exercise
        let enabling = enabling(Ok(true), Err("gsettings: not found".to_string()));

        // Verify
        assert!(matches!(enabling, Enabling::Refused(_)));
    }
}
