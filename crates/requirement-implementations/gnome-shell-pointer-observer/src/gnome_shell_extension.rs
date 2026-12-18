use std::collections::HashMap;
use std::process::Command;

use zbus::{Connection, OwnedVariant};

use crate::extension_state::ExtensionState;

const GNOME_SHELL_BUS_NAME: &str = "org.gnome.Shell";
const GNOME_SHELL_OBJECT_PATH: &str = "/org/gnome/Shell";
const EXTENSIONS_INTERFACE: &str = "org.gnome.Shell.Extensions";
const PROPERTIES_INTERFACE: &str = "org.freedesktop.DBus.Properties";

/// One extension, as GNOME Shell's `org.gnome.Shell.Extensions` interface
/// shows it and enables it, on the session bus.
pub(crate) struct GnomeShellExtension<'a> {
    pub(crate) connection: &'a Connection,
    pub(crate) uuid: &'static str,
}

impl GnomeShellExtension<'_> {
    /// Where GNOME Shell is with the extension, `Uninstalled` if it knows no
    /// extension of that UUID, or `None` while it is still loading it, or if
    /// it gives a state that this code does not know. An error while GNOME
    /// Shell does not answer yet, as while it starts.
    pub(crate) fn state(&self) -> zbus::Result<Option<ExtensionState>> {
        let information: HashMap<String, OwnedVariant> = self.call("GetExtensionInfo", &(self.uuid,))?;
        Ok(extension_state(&information))
    }

    /// Asks GNOME Shell to enable the extension, for this user, from now
    /// and at every login, as `gnome-extensions enable` does. Whether GNOME
    /// Shell knew it.
    pub(crate) fn enable(&self) -> zbus::Result<bool> {
        self.call("EnableExtension", &(self.uuid,))
    }

    /// Whether the user disabled the extension, in the Extensions app or with
    /// `gnome-extensions disable`: GNOME Shell then lists it in its setting
    /// `disabled-extensions`, and only then, and removes it from there when it
    /// enables it. Read through `gsettings`, which GNOME's settings
    /// come with, as GNOME Shell reads it, with the defaults of the system.
    pub(crate) fn disabled_by_the_user(&self) -> Result<bool, String> {
        let output = Command::new("gsettings")
            .args(["get", "org.gnome.shell", "disabled-extensions"])
            .output()
            .map_err(|error| format!("gsettings: {error}"))?;
        if !output.status.success() {
            return Err(format!("gsettings: {}", String::from_utf8_lossy(&output.stderr).trim()));
        }
        Ok(lists_uuid(&String::from_utf8_lossy(&output.stdout), self.uuid))
    }

    /// Why GNOME Shell could not start the extension, as it logged it.
    pub(crate) fn errors(&self) -> zbus::Result<Vec<String>> {
        self.call("GetExtensionErrors", &(self.uuid,))
    }

    /// Whether GNOME Shell runs any extension beside those of its session
    /// mode: the user may disable them all at once in the Extensions app.
    pub(crate) fn user_extensions_enabled(&self) -> zbus::Result<bool> {
        self.property("UserExtensionsEnabled")?.downcast_ref::<bool>()
    }

    /// GNOME Shell's version, such as `50.1`.
    pub(crate) fn shell_version(&self) -> zbus::Result<String> {
        self.property("ShellVersion")?.downcast_ref::<String>()
    }

    fn call<B, R>(&self, method: &str, body: &B) -> zbus::Result<R>
    where
        B: zbus::export::serde::Serialize + zbus::DynamicType,
        R: for<'d> zbus::wire::DynamicDeserialize<'d>,
    {
        zbus::block_on(self.connection.call_method(
            Some(GNOME_SHELL_BUS_NAME),
            GNOME_SHELL_OBJECT_PATH,
            Some(EXTENSIONS_INTERFACE),
            method,
            body,
        ))?
        .body()
        .deserialize()
    }

    fn property(&self, name: &str) -> zbus::Result<OwnedVariant> {
        zbus::block_on(self.connection.call_method(
            Some(GNOME_SHELL_BUS_NAME),
            GNOME_SHELL_OBJECT_PATH,
            Some(PROPERTIES_INTERFACE),
            "Get",
            &(EXTENSIONS_INTERFACE, name),
        ))?
        .body()
        .deserialize()
    }
}

/// The state of the extension that GNOME Shell describes with `information`.
/// GNOME Shell describes an extension that it does not know with no field at
/// all. At the login it makes an object of every extension, with no state,
/// then loads them one after another, and marks each in error, with no
/// message, before it loads it: only a real failure gives the error a
/// message. Both are still loading.
fn extension_state(information: &HashMap<String, OwnedVariant>) -> Option<ExtensionState> {
    if information.is_empty() {
        return Some(ExtensionState::Uninstalled);
    }
    let state = ExtensionState::from_number(information.get("state")?.downcast_ref::<f64>().ok()?)?;
    let error_message = information.get("error").and_then(|error| error.downcast_ref::<String>().ok());
    if state == ExtensionState::Error && error_message.is_none_or(|error_message| error_message.is_empty()) {
        return None;
    }
    Some(state)
}

/// Whether `strings`, a list of strings as `gsettings get` prints it, such as
/// `['a@example.com', 'b@example.com']`, holds `uuid`, which has no quote of
/// its own to escape.
fn lists_uuid(strings: &str, uuid: &str) -> bool {
    strings.contains(&format!("'{uuid}'"))
}

#[cfg(test)]
mod tests {
    use zbus::Variant;

    use super::*;

    fn owned(value: Variant) -> OwnedVariant {
        OwnedVariant::try_from(value).unwrap()
    }

    #[test]
    fn an_extension_described_without_any_field_is_uninstalled() {
        // Exercise and verify
        assert_eq!(extension_state(&HashMap::new()), Some(ExtensionState::Uninstalled));
    }

    #[test]
    fn an_extension_described_without_a_state_is_still_loading() {
        // Exercise
        let information = HashMap::from([
            ("uuid".to_string(), owned(Variant::from("cyrano@cyrano.help"))),
            ("error".to_string(), owned(Variant::from(""))),
        ]);
        let extension_state = extension_state(&information);

        // Verify
        assert_eq!(extension_state, None);
    }

    #[test]
    fn an_extension_in_error_without_a_message_is_still_loading() {
        // Exercise
        let information = HashMap::from([
            ("state".to_string(), owned(Variant::from(3.0))),
            ("error".to_string(), owned(Variant::from(""))),
        ]);
        let extension_state = extension_state(&information);

        // Verify
        assert_eq!(extension_state, None);
    }

    #[test]
    fn an_extension_in_error_with_a_message_has_failed() {
        // Exercise
        let information = HashMap::from([
            ("state".to_string(), owned(Variant::from(3.0))),
            ("error".to_string(), owned(Variant::from("SyntaxError: unexpected token"))),
        ]);
        let extension_state = extension_state(&information);

        // Verify
        assert_eq!(extension_state, Some(ExtensionState::Error));
    }

    #[test]
    fn an_active_extension_is_active() {
        // Exercise
        let information = HashMap::from([
            ("state".to_string(), owned(Variant::from(1.0))),
            ("error".to_string(), owned(Variant::from(""))),
        ]);
        let extension_state = extension_state(&information);

        // Verify
        assert_eq!(extension_state, Some(ExtensionState::Active));
    }

    #[test]
    fn a_list_that_holds_the_uuid_lists_it() {
        // Exercise and verify
        assert!(lists_uuid("['other@example.com', 'cyrano@cyrano.help']\n", "cyrano@cyrano.help"));
    }

    #[test]
    fn an_empty_list_does_not_list_the_uuid() {
        // Exercise and verify
        assert!(!lists_uuid("@as []\n", "cyrano@cyrano.help"));
    }

    #[test]
    fn a_list_of_a_uuid_that_ends_like_it_does_not_list_the_uuid() {
        // Exercise and verify
        assert!(!lists_uuid("['not-cyrano@cyrano.help']\n", "cyrano@cyrano.help"));
    }
}
