use std::sync::mpsc::Receiver;
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use global_hotkey::hotkey::HotKey;
use zbus::Connection;

use crate::BoundTriggers;
use crate::global_shortcuts_portal::global_shortcuts_session::{GlobalShortcutsSession, PortalShortcut};
use crate::global_shortcuts_portal::portal_listened_shortcut::{PortalListenedShortcut, SHORTCUT_ID};
use crate::global_shortcuts_portal::portal_request::PortalFailure;
use crate::global_shortcuts_portal::preferred_trigger::preferred_trigger;
use crate::text::UserInterfaceText;

/// How many times, and how long apart, a binding that the portal did not
/// answer is tried again: the desktop app starts with the desktop session,
/// when the portal may still be starting. After that, the shortcuts wait for
/// a change of its keys, or the next start.
const RETRIES: u32 = 5;
const RETRY_INTERVAL: Duration = Duration::from_secs(5);

/// The shortcut to bind, as the configuration asks for it, with its
/// description in the desktop app's language.
#[derive(Clone, Copy)]
pub(crate) struct RequestedBinding {
    pub(crate) shortcut: HotKey,
    pub(crate) user_interface_text: &'static UserInterfaceText,
}

/// Binds the shortcut of `requested_bindings` on `connection`, the last one
/// received when several wait, until they end, and keeps the session that
/// bound it, with the trigger it bound it to, in
/// `portal_listened_shortcut`, calling `wake` when those change.
///
/// A shortcut that the portal answered for is not bound again until its keys
/// change, so that a dialog that the user cancelled shows again only then,
/// or at the next start. A change of the language alone binds nothing
/// again: GNOME keeps the description of the shortcut that the user first
/// added, whatever a later binding describes.
pub(crate) fn bind_requested_shortcuts(
    requested_bindings: &Receiver<RequestedBinding>,
    connection: &Connection,
    portal_listened_shortcut: &Mutex<PortalListenedShortcut>,
    wake: &(dyn Fn() + Send + Sync),
) {
    let mut session: Option<GlobalShortcutsSession> = None;
    let mut answered_shortcut = None;
    while let Ok(first_binding) = requested_bindings.recv() {
        let binding = requested_bindings.try_iter().last().unwrap_or(first_binding);
        if answered_shortcut == Some(binding.shortcut) {
            continue;
        }
        // Closed before binding anew: GNOME grabs a trigger for one session
        // only, so a new session's would not work while this one is open,
        // and this one's closing would then leave it grabbed for neither.
        drop(session.take());
        portal_listened_shortcut.lock().unwrap_or_else(PoisonError::into_inner).bind(None, BoundTriggers::default());
        wake();
        let portal_shortcut = portal_shortcut(&binding);
        answered_shortcut = None;
        for retry in 0..=RETRIES {
            match bind(connection, &portal_shortcut) {
                Ok((bound_session, bound_triggers)) => {
                    portal_listened_shortcut
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .bind(Some(bound_session.handle().clone()), bound_triggers);
                    session = Some(bound_session);
                    answered_shortcut = Some(binding.shortcut);
                    break;
                }
                Err(PortalFailure::Answered(reason)) => {
                    eprintln!("cyrano: the shortcut is not bound: {reason}");
                    answered_shortcut = Some(binding.shortcut);
                    break;
                }
                Err(PortalFailure::Unanswered(reason)) if retry < RETRIES => {
                    eprintln!("cyrano: the shortcut is not bound yet, again in {RETRY_INTERVAL:?}: {reason}");
                    thread::sleep(RETRY_INTERVAL);
                }
                Err(PortalFailure::Unanswered(reason)) => {
                    eprintln!("cyrano: the shortcut is not bound, until it changes: {reason}");
                }
            }
        }
        wake();
    }
}

/// Binds `portal_shortcut` in a new session on `connection`: the session,
/// which keeps it bound until it is dropped, and the trigger it bound it to.
pub(crate) fn bind(
    connection: &Connection,
    portal_shortcut: &PortalShortcut,
) -> Result<(GlobalShortcutsSession, BoundTriggers), PortalFailure> {
    let session = GlobalShortcutsSession::create(connection)?;
    let bound_triggers = session.bind(std::slice::from_ref(portal_shortcut))?;
    Ok((session, bound_triggers))
}

/// The shortcut of `binding` as the portal binds it, described as the tray
/// menu's item that does the same, which the desktop shows in its dialog and
/// its settings.
pub(crate) fn portal_shortcut(binding: &RequestedBinding) -> PortalShortcut {
    PortalShortcut {
        shortcut_id: SHORTCUT_ID,
        description: binding.user_interface_text.tray_menu_start_ai_support_session,
        preferred_trigger: preferred_trigger(binding.shortcut),
    }
}
