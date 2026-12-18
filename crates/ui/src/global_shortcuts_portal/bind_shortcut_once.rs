use zbus::Connection;

use crate::global_shortcuts_portal::bind_requested_shortcuts::{RequestedBinding, bind, portal_shortcut};
use crate::text::UserInterfaceText;
use crate::{BoundTriggers, UserInterfaceConfiguration};

/// Binds the shortcut of `user_interface_configuration` through the global
/// shortcuts portal on `connection`, exactly as the desktop app binds it at
/// its start, and lets it go at once: the setup wizard brings up GNOME's
/// dialog "Add Keyboard Shortcuts" so, before the desktop app first starts,
/// and GNOME keeps the trigger chosen there, with its description, under the
/// app ID that `connection` is registered with, which the desktop app
/// shares: it then binds it without asking. Waits for the user's answer.
/// Returns the trigger that GNOME bound it to, or why it bound none, as when
/// the user cancelled the dialog.
pub fn bind_shortcut_once(
    connection: &Connection,
    user_interface_configuration: &UserInterfaceConfiguration,
) -> Result<BoundTriggers, String> {
    let requested_binding = RequestedBinding {
        shortcut: user_interface_configuration.shortcut,
        user_interface_text: UserInterfaceText::of(user_interface_configuration.language),
    };
    // The session closes as it is dropped here.
    let (_session, bound_triggers) =
        bind(connection, &portal_shortcut(&requested_binding)).map_err(|portal_failure| portal_failure.to_string())?;
    Ok(bound_triggers)
}
