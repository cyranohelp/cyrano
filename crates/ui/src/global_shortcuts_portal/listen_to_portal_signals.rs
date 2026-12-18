use std::collections::HashMap;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Instant;

use cyrano_ai_support_session::{Command, Phase, PublishedState};
use futures_lite::StreamExt;
use global_hotkey::HotKeyState;
use zbus::{Connection, OwnedObjectPath, OwnedVariant};

use crate::global_shortcuts_portal::global_shortcuts_session::{ListedShortcuts, bound_triggers_of};
use crate::global_shortcuts_portal::portal_listened_shortcut::PortalListenedShortcut;
use crate::global_shortcuts_portal::portal_request::{
    CALL_TIMEOUT, DESKTOP_PORTAL, GLOBAL_SHORTCUTS_INTERFACE, within,
};

/// What the thread of the portal's signals wakes for.
enum PortalEvent {
    Signal(zbus::Message),
    /// A held shortcut's next repeat is overdue.
    RepeatOverdue,
}

/// Subscribes to the global shortcuts portal's signals on `connection`, and
/// reads them on a thread of its own until the process ends: an activation
/// or a deactivation of a shortcut of the session in
/// `portal_listened_shortcut` sends its command on `commands`, as the
/// published state says whether the desktop app listens, and so does a held
/// shortcut whose repeats stop, as GNOME reports no release of a key whose
/// modifier was let go first; a change of its triggers, as in GNOME's
/// Settings, replaces them there and calls `wake`.
pub(crate) fn listen_to_portal_signals(
    connection: &Connection,
    portal_listened_shortcut: &Arc<Mutex<PortalListenedShortcut>>,
    published_state: PublishedState,
    commands: Sender<Command>,
    wake: Arc<dyn Fn() + Send + Sync>,
) -> Result<(), String> {
    let describe = |error: zbus::Error| format!("the global shortcuts portal's signals: {error}");
    let unsubscribed =
        || format!("the session bus did not subscribe to the portal's signals within {} s", CALL_TIMEOUT.as_secs());
    let signals = zbus::block_on(async {
        // Without caching the portal's properties, which a proxy would
        // otherwise ask for, with no bound.
        let global_shortcuts: zbus::Proxy<'static> = zbus::proxy::Builder::new(connection)
            .destination(DESKTOP_PORTAL.0)
            .path(DESKTOP_PORTAL.1)
            .interface(GLOBAL_SHORTCUTS_INTERFACE)
            .cache_properties(zbus::proxy::CacheProperties::No)
            .build()
            .await
            .map_err(describe)?;
        // The subscription is a call to the bus.
        within(CALL_TIMEOUT, global_shortcuts.receive_all_signals()).await.ok_or_else(unsubscribed)?.map_err(describe)
    })?;
    let portal_listened_shortcut = portal_listened_shortcut.clone();
    thread::spawn(move || {
        zbus::block_on(async {
            let mut signals = signals;
            loop {
                let release_deadline =
                    portal_listened_shortcut.lock().unwrap_or_else(PoisonError::into_inner).release_deadline();
                let signal = async { signals.next().await.map(PortalEvent::Signal) };
                let repeat_overdue = async {
                    match release_deadline {
                        Some(release_deadline) => async_io::Timer::at(release_deadline).await,
                        None => futures_lite::future::pending().await,
                    };
                    Some(PortalEvent::RepeatOverdue)
                };
                let Some(event) = futures_lite::future::or(signal, repeat_overdue).await else {
                    return;
                };
                let listening = matches!(published_state.current().phase, Phase::Listening { .. });
                let event_commands = match event {
                    PortalEvent::Signal(signal) => {
                        signal_command(&signal, &portal_listened_shortcut, listening, &*wake).into_iter().collect()
                    }
                    PortalEvent::RepeatOverdue => portal_listened_shortcut
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .release_lapsed(Instant::now(), listening),
                };
                for command in event_commands {
                    // The AI support session ends only when the program ends, after the windows.
                    let _ = commands.send(command);
                }
            }
        });
    });
    Ok(())
}

/// The command of the portal's `signal`, read against
/// `portal_listened_shortcut`, while the desktop app is `listening` or not;
/// a change of the triggers replaces them there and calls `wake`.
fn signal_command(
    signal: &zbus::Message,
    portal_listened_shortcut: &Mutex<PortalListenedShortcut>,
    listening: bool,
    wake: &(dyn Fn() + Send + Sync),
) -> Option<Command> {
    let header = signal.header();
    let hot_key_state = match header.member().map(|member| member.as_str()) {
        Some("Activated") => HotKeyState::Pressed,
        Some("Deactivated") => HotKeyState::Released,
        Some("ShortcutsChanged") => {
            let (session, listed): (OwnedObjectPath, ListedShortcuts) = signal.body().deserialize().ok()?;
            let bound_triggers = bound_triggers_of(listed);
            let mut listened = portal_listened_shortcut.lock().unwrap_or_else(PoisonError::into_inner);
            // A change sent before a new binding may name a session closed
            // since.
            if listened.session.as_ref() == Some(&session) {
                listened.bound_triggers = bound_triggers;
                drop(listened);
                wake();
            }
            return None;
        }
        _other_signal => return None,
    };
    let activation: (OwnedObjectPath, String, u64, HashMap<String, OwnedVariant>) = signal.body().deserialize().ok()?;
    let (session, shortcut_id, timestamp, _options) = activation;
    portal_listened_shortcut.lock().unwrap_or_else(PoisonError::into_inner).command(
        &session,
        &shortcut_id,
        hot_key_state,
        (timestamp, Instant::now()),
        listening,
    )
}
