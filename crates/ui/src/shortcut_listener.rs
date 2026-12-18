use std::sync::Arc;
use std::sync::mpsc::Sender;

use cyrano_ai_support_session::{Command, PublishedState};
use global_hotkey::hotkey::HotKey;

use crate::hot_key_shortcut_listener::HotKeyShortcutListener;
use crate::text::UserInterfaceText;
use crate::{BoundTriggers, ShortcutMode};

/// The shortcut to register, the one that asks for help, and how it works.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RequestedShortcut {
    pub(crate) shortcut: HotKey,
    pub(crate) shortcut_mode: ShortcutMode,
}

impl RequestedShortcut {
    /// The shortcut, unless it is `registered_shortcut`: the shortcut, if it
    /// does not work.
    pub(crate) fn unregistered(&self, registered_shortcut: Option<HotKey>) -> Option<HotKey> {
        (registered_shortcut != Some(self.shortcut)).then_some(self.shortcut)
    }
}

/// What makes the shortcut work in any application: global-hotkey, which
/// registers them with the system on macOS and X11, or, under Wayland, the
/// global shortcuts portal, on the desktop app's connection to the desktop
/// portal.
#[derive(Clone)]
pub(crate) enum ShortcutSystem {
    GlobalHotKey,
    #[cfg(not(target_os = "macos"))]
    GlobalShortcutsPortal(zbus::Connection),
    /// Under Wayland without a connection to the desktop portal, which
    /// nothing replaces: the reason.
    #[cfg(not(target_os = "macos"))]
    Unavailable(String),
}

/// The shortcut that asks for help in any application, which starts an AI
/// support session and ends the speech as its mode says.
pub(crate) enum ShortcutListener {
    HotKey(HotKeyShortcutListener),
    #[cfg(not(target_os = "macos"))]
    Portal(crate::global_shortcuts_portal::portal_shortcut_listener::PortalShortcutListener),
}

/// What became of the shortcut asked for: the keys that the tray menu shows
/// beside its item, the shortcut if it does not work, for the settings window,
/// and the triggers that the desktop bound them to, which the tray menu
/// shows instead under Wayland.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ShortcutRegistrations {
    pub(crate) shown_shortcut: Option<HotKey>,
    pub(crate) unregistered_shortcut: Option<HotKey>,
    pub(crate) bound_triggers: BoundTriggers,
}

impl ShortcutListener {
    /// Starts listening through `shortcut_system`, with no shortcut
    /// registered: `change` registers it. The shortcut sends its commands
    /// on `commands`; `wake` is called when the registrations change on their
    /// own, as when the user answers the desktop's dialog.
    pub(crate) fn start(
        shortcut_system: &ShortcutSystem,
        published_state: PublishedState,
        commands: Sender<Command>,
        #[cfg_attr(
            target_os = "macos",
            expect(unused_variables, reason = "only the portal's registrations change alone")
        )]
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<ShortcutListener, String> {
        match shortcut_system {
            ShortcutSystem::GlobalHotKey => {
                HotKeyShortcutListener::start(published_state, commands).map(ShortcutListener::HotKey)
            }
            #[cfg(not(target_os = "macos"))]
            ShortcutSystem::GlobalShortcutsPortal(connection) => {
                crate::global_shortcuts_portal::portal_shortcut_listener::PortalShortcutListener::start(
                    connection.clone(),
                    published_state,
                    commands,
                    wake,
                )
                .map(ShortcutListener::Portal)
            }
            #[cfg(not(target_os = "macos"))]
            ShortcutSystem::Unavailable(reason) => Err(format!("the shortcuts: {reason}")),
        }
    }

    /// Registers `requested_shortcut` in place of the current one, described
    /// in `user_interface_text`'s language where the desktop shows it.
    /// Returns the error of its registration, where it is known at once.
    pub(crate) fn change(
        &mut self,
        requested_shortcut: RequestedShortcut,
        #[cfg_attr(target_os = "macos", expect(unused_variables, reason = "only the portal describes the shortcuts"))]
        user_interface_text: &'static UserInterfaceText,
    ) -> Result<(), String> {
        match self {
            ShortcutListener::HotKey(hot_key_shortcut_listener) => hot_key_shortcut_listener.change(requested_shortcut),
            #[cfg(not(target_os = "macos"))]
            ShortcutListener::Portal(portal_shortcut_listener) => {
                portal_shortcut_listener.change(requested_shortcut, user_interface_text);
                Ok(())
            }
        }
    }

    /// What became of `requested_shortcut`, the last one asked for.
    pub(crate) fn registrations(&self, requested_shortcut: RequestedShortcut) -> ShortcutRegistrations {
        match self {
            ShortcutListener::HotKey(hot_key_shortcut_listener) => {
                let registered_shortcut = hot_key_shortcut_listener.registered_shortcut();
                ShortcutRegistrations {
                    shown_shortcut: registered_shortcut,
                    unregistered_shortcut: requested_shortcut.unregistered(registered_shortcut),
                    bound_triggers: BoundTriggers { shortcut: None },
                }
            }
            #[cfg(not(target_os = "macos"))]
            ShortcutListener::Portal(portal_shortcut_listener) => {
                portal_registrations(requested_shortcut, portal_shortcut_listener.bound_triggers())
            }
        }
    }
}

/// What became of `requested_shortcut` under the global shortcuts portal,
/// which bound it to `bound_triggers`: the tray menu shows that, and no
/// keys, and a shortcut that is not bound does not work.
#[cfg(not(target_os = "macos"))]
fn portal_registrations(requested_shortcut: RequestedShortcut, bound_triggers: BoundTriggers) -> ShortcutRegistrations {
    ShortcutRegistrations {
        shown_shortcut: None,
        unregistered_shortcut: bound_triggers.shortcut.is_none().then_some(requested_shortcut.shortcut),
        bound_triggers,
    }
}

#[cfg(test)]
mod tests {
    use global_hotkey::hotkey::Code;

    use super::*;

    #[test]
    fn a_shortcut_asked_for_and_not_registered_is_unregistered() {
        // Setup SUT
        let requested_shortcut =
            RequestedShortcut { shortcut: HotKey::new(None, Code::F10), shortcut_mode: ShortcutMode::PushToTalk };

        // Exercise
        let unregistered_shortcut = requested_shortcut.unregistered(None);

        // Verify
        assert_eq!(unregistered_shortcut, Some(HotKey::new(None, Code::F10)));
    }

    #[test]
    fn a_shortcut_asked_for_and_registered_is_not_unregistered() {
        // Setup SUT
        let f10 = HotKey::new(None, Code::F10);
        let requested_shortcut = RequestedShortcut { shortcut: f10, shortcut_mode: ShortcutMode::PushToTalk };

        // Exercise
        let unregistered_shortcut = requested_shortcut.unregistered(Some(f10));

        // Verify
        assert_eq!(unregistered_shortcut, None);
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn under_the_portal_a_shortcut_asked_for_and_not_bound_is_unregistered() {
        // Setup SUT
        let f12 = HotKey::new(None, Code::F12);
        let requested_shortcut = RequestedShortcut { shortcut: f12, shortcut_mode: ShortcutMode::PushToTalk };

        // Exercise
        let shortcut_registrations = portal_registrations(requested_shortcut, BoundTriggers { shortcut: None });

        // Verify
        assert_eq!(shortcut_registrations.unregistered_shortcut, Some(f12));
    }
}
