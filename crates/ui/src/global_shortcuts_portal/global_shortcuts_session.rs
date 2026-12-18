use std::collections::HashMap;

use zbus::{Connection, ObjectPath, OwnedObjectPath, OwnedVariant, Variant};

use crate::BoundTriggers;
use crate::global_shortcuts_portal::portal_listened_shortcut::SHORTCUT_ID;
use crate::global_shortcuts_portal::portal_request::{
    CALL_TIMEOUT, DESKTOP_PORTAL, PortalFailure, PortalOptions, bounded_call, handle_token, portal_request,
};

/// The shortcuts as the portal lists them, each its ID and its properties.
pub(crate) type ListedShortcuts = Vec<(String, HashMap<String, OwnedVariant>)>;

/// One shortcut that a session binds: the portal's ID of it, what it does,
/// which the desktop's dialog and its settings show, and the trigger that the
/// desktop app proposes for it, which the desktop takes only for a shortcut
/// that it has no trigger of yet.
pub(crate) struct PortalShortcut {
    pub(crate) shortcut_id: &'static str,
    pub(crate) description: &'static str,
    pub(crate) preferred_trigger: Option<String>,
}

/// A session of the global shortcuts portal, which binds the shortcuts once:
/// its triggers stay bound until it is dropped, which closes it. GNOME refuses
/// a second binding in the same session, and grabs a trigger for one session
/// only, so a change of the shortcuts closes the session before a new one
/// binds them.
pub(crate) struct GlobalShortcutsSession {
    connection: Connection,
    handle: OwnedObjectPath,
}

impl GlobalShortcutsSession {
    /// Opens a session on `connection`, registered under the desktop app's
    /// app ID: the portal refuses a connection without one.
    pub(crate) fn create(connection: &Connection) -> Result<GlobalShortcutsSession, PortalFailure> {
        let results = portal_request(
            connection,
            "CreateSession",
            |token| {
                let options: PortalOptions = HashMap::from([
                    ("handle_token", Variant::from(token)),
                    ("session_handle_token", handle_token().into()),
                ]);
                (options,)
            },
            Some(CALL_TIMEOUT),
        )?;
        // A string in the portal's later versions, an object path before.
        let handle = results
            .get("session_handle")
            .and_then(|session_handle| {
                let session_handle = unwrapped(session_handle);
                if let Variant::Str(handle) = session_handle {
                    OwnedObjectPath::try_from(handle.as_str()).ok()
                } else if let Variant::ObjectPath(handle) = session_handle {
                    Some(handle.clone().into())
                } else {
                    None
                }
            })
            .ok_or_else(|| PortalFailure::Answered("the global shortcuts portal gave no session".to_string()))?;
        Ok(GlobalShortcutsSession { connection: connection.clone(), handle })
    }

    pub(crate) fn handle(&self) -> &OwnedObjectPath {
        &self.handle
    }

    /// Binds `portal_shortcuts`: the first time the desktop shows its dialog,
    /// "Add Keyboard Shortcuts" on GNOME, with the shortcuts that it has no
    /// trigger of yet and their preferred triggers, and waits for the user to
    /// add or change them, or to cancel, which fails the whole binding; after
    /// that, it binds them at once to the triggers that it keeps. Returns
    /// the triggers that it bound them to.
    pub(crate) fn bind(&self, portal_shortcuts: &[PortalShortcut]) -> Result<BoundTriggers, PortalFailure> {
        let shortcuts: Vec<(&str, HashMap<&str, Variant>)> = portal_shortcuts
            .iter()
            .map(|portal_shortcut| {
                let mut properties = HashMap::from([("description", Variant::from(portal_shortcut.description))]);
                if let Some(preferred_trigger) = &portal_shortcut.preferred_trigger {
                    properties.insert("preferred_trigger", Variant::from(preferred_trigger.as_str()));
                }
                (portal_shortcut.shortcut_id, properties)
            })
            .collect();
        let session_handle = ObjectPath::from(&self.handle);
        let results = portal_request(
            &self.connection,
            "BindShortcuts",
            |token| {
                let options: PortalOptions = HashMap::from([("handle_token", Variant::from(token))]);
                (session_handle, shortcuts, "", options)
            },
            None,
        )?;
        Ok(results.get("shortcuts").map(bound_triggers_of_value).unwrap_or_default())
    }
}

impl Drop for GlobalShortcutsSession {
    fn drop(&mut self) {
        let closed = bounded_call(
            &self.connection,
            (DESKTOP_PORTAL.0, self.handle.as_str(), "org.freedesktop.portal.Session"),
            "Close",
            &(),
        );
        if let Err(error) = closed {
            eprintln!("cyrano: the global shortcuts portal's session did not close: {error}");
        }
    }
}

/// The bound triggers of the portal's `a(sa{sv})` list, as the answer to
/// `BindShortcuts` gives it in a variant.
fn bound_triggers_of_value(shortcuts: &OwnedVariant) -> BoundTriggers {
    match unwrapped(shortcuts).try_clone().and_then(Vec::try_from) {
        Ok(listed) => bound_triggers_of(listed),
        Err(error) => {
            eprintln!("cyrano: the global shortcuts portal listed its shortcuts in a shape of its own: {error}");
            BoundTriggers::default()
        }
    }
}

/// The bound trigger of the shortcut among those that the portal lists, in
/// `ShortcutsChanged` as in the answer to `BindShortcuts`: GNOME's
/// description of its triggers. GNOME describes one or two triggers only, so
/// a shortcut with three or more counts as not bound, though it works.
pub(crate) fn bound_triggers_of(listed: ListedShortcuts) -> BoundTriggers {
    let trigger_description = || {
        let (_, properties) = listed.iter().find(|(shortcut_id, _)| shortcut_id == SHORTCUT_ID)?;
        if let Variant::Str(trigger_description) = unwrapped(properties.get("trigger_description")?) {
            Some(trigger_description.to_string())
        } else {
            None
        }
    };
    BoundTriggers { shortcut: trigger_description() }
}

/// `value` without the variant that a dictionary of variants may wrap it in.
fn unwrapped<'a>(value: &'a Variant<'a>) -> &'a Variant<'a> {
    if let Variant::Variant(inner) = value { inner } else { value }
}
