use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use cyrano_ai_support_session::{Command, PublishedState};
use zbus::Connection;

use crate::global_shortcuts_portal::bind_requested_shortcuts::{RequestedBinding, bind_requested_shortcuts};
use crate::global_shortcuts_portal::listen_to_portal_signals::listen_to_portal_signals;
use crate::global_shortcuts_portal::portal_listened_shortcut::PortalListenedShortcut;
use crate::shortcut_listener::RequestedShortcut;
use crate::text::UserInterfaceText;
use crate::{BoundTriggers, ShortcutMode};

/// The shortcut under Wayland, where an application sees no key pressed in
/// another's window: the global shortcuts portal binds it, on the desktop
/// app's connection to the desktop portal, which names it by its app ID. The
/// desktop app only proposes its trigger: the desktop asks the user, once,
/// in its own dialog, and keeps the trigger that the user chose, which the
/// user may change in its settings since. It stays bound until this is
/// dropped, with the process.
pub(crate) struct PortalShortcutListener {
    portal_listened_shortcut: Arc<Mutex<PortalListenedShortcut>>,
    /// The shortcut to bind, which a thread binds at each change in turn,
    /// since binding may wait for the user's answer in the desktop's dialog.
    requested_bindings: Sender<RequestedBinding>,
}

impl PortalShortcutListener {
    /// Listens to the portal's signals on `connection`, with no shortcut
    /// bound yet: `change` binds it. It sends the shortcut's commands on
    /// `commands`, and calls `wake` whenever the bound triggers change.
    pub(crate) fn start(
        connection: Connection,
        published_state: PublishedState,
        commands: Sender<Command>,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<PortalShortcutListener, String> {
        let portal_listened_shortcut = Arc::new(Mutex::new(PortalListenedShortcut {
            session: None,
            bound_triggers: BoundTriggers::default(),
            // Read only for the signals of a bound shortcut, which the first
            // change, binding it, sets with its own mode.
            shortcut_mode: ShortcutMode::PushToTalk,
            held: None,
        }));
        let (requested_binding_sender, requested_bindings) = mpsc::channel();
        listen_to_portal_signals(&connection, &portal_listened_shortcut, published_state, commands, wake.clone())?;
        let binder_listened_shortcut = portal_listened_shortcut.clone();
        thread::spawn(move || {
            bind_requested_shortcuts(&requested_bindings, &connection, &binder_listened_shortcut, &*wake);
        });
        Ok(PortalShortcutListener { portal_listened_shortcut, requested_bindings: requested_binding_sender })
    }

    /// Takes the mode of `requested_shortcut` at once, and binds it in place
    /// of the bound one, in the background: `bound_triggers` then says, once
    /// the desktop has bound it, the trigger it bound it to.
    pub(crate) fn change(
        &mut self,
        requested_shortcut: RequestedShortcut,
        user_interface_text: &'static UserInterfaceText,
    ) {
        self.portal_listened_shortcut.lock().unwrap_or_else(PoisonError::into_inner).shortcut_mode =
            requested_shortcut.shortcut_mode;
        // The thread ends only with the process.
        let _ = self
            .requested_bindings
            .send(RequestedBinding { shortcut: requested_shortcut.shortcut, user_interface_text });
    }

    pub(crate) fn bound_triggers(&self) -> BoundTriggers {
        self.portal_listened_shortcut.lock().unwrap_or_else(PoisonError::into_inner).bound_triggers.clone()
    }
}
