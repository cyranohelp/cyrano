use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, PoisonError};

use cyrano_ai_support_session::{Command, Phase, PublishedState};
use global_hotkey::hotkey::HotKey;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager};

use crate::ShortcutMode;
use crate::listened_shortcut::ListenedShortcut;
use crate::shortcut_listener::RequestedShortcut;

/// The shortcut on macOS and X11, registered with the system by
/// global-hotkey in any application. The registration lasts until this is
/// dropped. On macOS it must be made and changed on the main thread. The
/// desktop app makes one, since the handler of the shortcut's events can be
/// installed only once per process.
pub(crate) struct HotKeyShortcutListener {
    global_hot_key_manager: GlobalHotKeyManager,
    /// The shortcut last asked for, whether its registration succeeded or
    /// not, and `None` before the first change. A change registers it again
    /// only when its keys change, so that a key another application holds
    /// fails once per change rather than at every reload of the configuration.
    requested_shortcut: Option<RequestedShortcut>,
    /// What the handler of the shortcut's events reads: global-hotkey keeps
    /// the first handler installed and drops the others, so every change
    /// reaches it here.
    listened_shortcut: Arc<Mutex<ListenedShortcut>>,
}

/// The registrations with the system, which tests replace.
trait HotKeyRegistry {
    fn register(&self, hot_key: HotKey) -> global_hotkey::Result<()>;
    fn unregister(&self, hot_key: HotKey) -> global_hotkey::Result<()>;
}

impl HotKeyRegistry for GlobalHotKeyManager {
    fn register(&self, hot_key: HotKey) -> global_hotkey::Result<()> {
        GlobalHotKeyManager::register(self, hot_key)
    }

    fn unregister(&self, hot_key: HotKey) -> global_hotkey::Result<()> {
        GlobalHotKeyManager::unregister(self, hot_key)
    }
}

/// What a change of the registration left: the shortcut registered, the
/// error of its registration, if it failed, and that of the old key's
/// unregistration.
#[derive(Debug, PartialEq, Eq)]
struct Reregistration {
    registered_shortcut: Option<HotKey>,
    shortcut_error: Option<String>,
    unregistration_error: Option<String>,
}

impl HotKeyShortcutListener {
    /// Installs the handler of the shortcut's events, with no shortcut
    /// registered: `change` registers it.
    pub(crate) fn start(
        published_state: PublishedState,
        commands: Sender<Command>,
    ) -> Result<HotKeyShortcutListener, String> {
        let global_hot_key_manager = GlobalHotKeyManager::new().map_err(|error| format!("the shortcuts: {error}"))?;
        let listened_shortcut = Arc::new(Mutex::new(ListenedShortcut {
            registered_shortcut: None,
            // Read only for the events of a registered shortcut, which the
            // first change, registering it, sets with its own mode.
            shortcut_mode: ShortcutMode::PushToTalk,
        }));
        let handler_listened_shortcut = listened_shortcut.clone();
        GlobalHotKeyEvent::set_event_handler(Some(move |global_hot_key_event: GlobalHotKeyEvent| {
            let listened_shortcut = *handler_listened_shortcut.lock().unwrap_or_else(PoisonError::into_inner);
            let listening = matches!(published_state.current().phase, Phase::Listening { .. });
            if let Some(command) = listened_shortcut.command(global_hot_key_event, listening) {
                // The AI support session ends only when the program ends, after the windows.
                let _ = commands.send(command);
            }
        }));
        Ok(HotKeyShortcutListener { global_hot_key_manager, requested_shortcut: None, listened_shortcut })
    }

    /// Registers `requested_shortcut` in place of the current one, with the
    /// same manager: on X11 a new one would race the old one's thread for the
    /// keys. Returns the error of its registration; `registered_shortcut`
    /// then says whether it is registered.
    pub(crate) fn change(&mut self, requested_shortcut: RequestedShortcut) -> Result<(), String> {
        // Only a change writes it, so it cannot change while the
        // registration, unlocked for the events meanwhile, takes place.
        let registered_shortcut =
            self.listened_shortcut.lock().unwrap_or_else(PoisonError::into_inner).registered_shortcut;
        let reregistration =
            reregister(&self.global_hot_key_manager, self.requested_shortcut, registered_shortcut, requested_shortcut);
        self.requested_shortcut = Some(requested_shortcut);
        *self.listened_shortcut.lock().unwrap_or_else(PoisonError::into_inner) = ListenedShortcut {
            registered_shortcut: reregistration.registered_shortcut,
            shortcut_mode: requested_shortcut.shortcut_mode,
        };
        if let Some(error) = reregistration.unregistration_error {
            eprintln!("cyrano: {error}");
        }
        reregistration.shortcut_error.map_or(Ok(()), Err)
    }

    /// The shortcut registered by the last change, if its registration
    /// succeeded.
    pub(crate) fn registered_shortcut(&self) -> Option<HotKey> {
        self.listened_shortcut.lock().unwrap_or_else(PoisonError::into_inner).registered_shortcut
    }
}

/// Registers `new_shortcut` in place of `requested_shortcut`, whose keys are
/// registered as `registered_shortcut` says. The shortcut is registered
/// again only when its keys change, the old ones first unregistered.
fn reregister(
    hot_key_registry: &impl HotKeyRegistry,
    requested_shortcut: Option<RequestedShortcut>,
    registered_shortcut: Option<HotKey>,
    new_shortcut: RequestedShortcut,
) -> Reregistration {
    if requested_shortcut.is_some_and(|requested_shortcut| new_shortcut.shortcut == requested_shortcut.shortcut) {
        return Reregistration { registered_shortcut, shortcut_error: None, unregistration_error: None };
    }
    // A key that failed to unregister is no longer listened to all the same.
    let unregistration_error = registered_shortcut.and_then(|registered_shortcut| {
        hot_key_registry.unregister(registered_shortcut).err().map(describe(registered_shortcut))
    });
    match hot_key_registry.register(new_shortcut.shortcut) {
        Ok(()) => Reregistration {
            registered_shortcut: Some(new_shortcut.shortcut),
            shortcut_error: None,
            unregistration_error,
        },
        Err(error) => Reregistration {
            registered_shortcut: None,
            shortcut_error: Some(describe(new_shortcut.shortcut)(error)),
            unregistration_error,
        },
    }
}

fn describe(shortcut: HotKey) -> impl Fn(global_hotkey::Error) -> String {
    move |error| format!("the shortcut {}: {error}", shortcut.into_string())
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use global_hotkey::hotkey::Code;

    use super::*;

    /// The system's registrations: a key is refused while it is registered,
    /// or while another application holds it.
    struct FakeHotKeyRegistry {
        registered_hot_keys: RefCell<Vec<HotKey>>,
        hot_keys_of_other_applications: Vec<HotKey>,
    }

    impl HotKeyRegistry for FakeHotKeyRegistry {
        fn register(&self, hot_key: HotKey) -> global_hotkey::Result<()> {
            let mut registered_hot_keys = self.registered_hot_keys.borrow_mut();
            if registered_hot_keys.contains(&hot_key) || self.hot_keys_of_other_applications.contains(&hot_key) {
                return Err(global_hotkey::Error::AlreadyRegistered(hot_key));
            }
            registered_hot_keys.push(hot_key);
            Ok(())
        }

        fn unregister(&self, hot_key: HotKey) -> global_hotkey::Result<()> {
            self.registered_hot_keys.borrow_mut().retain(|registered_hot_key| *registered_hot_key != hot_key);
            Ok(())
        }
    }

    #[test]
    fn changing_the_shortcuts_keys_registers_the_new_keys_in_place_of_the_old() {
        // Setup mocks
        let f10 = HotKey::new(None, Code::F10);
        let f11 = HotKey::new(None, Code::F11);
        let fake_hot_key_registry =
            FakeHotKeyRegistry { registered_hot_keys: RefCell::new(vec![f10]), hot_keys_of_other_applications: vec![] };

        // Exercise
        let reregistration = reregister(
            &fake_hot_key_registry,
            Some(RequestedShortcut { shortcut: f10, shortcut_mode: ShortcutMode::PushToTalk }),
            Some(f10),
            RequestedShortcut { shortcut: f11, shortcut_mode: ShortcutMode::PushToTalk },
        );

        // Verify
        assert_eq!(
            reregistration,
            Reregistration { registered_shortcut: Some(f11), shortcut_error: None, unregistration_error: None }
        );
    }

    #[test]
    fn a_shortcut_on_a_key_held_elsewhere_gives_its_error_and_is_not_registered() {
        // Setup mocks
        let f10 = HotKey::new(None, Code::F10);
        let fake_hot_key_registry =
            FakeHotKeyRegistry { registered_hot_keys: RefCell::new(vec![]), hot_keys_of_other_applications: vec![f10] };

        // Exercise
        let reregistration = reregister(
            &fake_hot_key_registry,
            None,
            None,
            RequestedShortcut { shortcut: f10, shortcut_mode: ShortcutMode::PushToTalk },
        );

        // Verify
        assert!(reregistration.registered_shortcut.is_none() && reregistration.shortcut_error.is_some());
    }

    #[test]
    fn a_change_of_the_mode_alone_does_not_register_the_shortcut_again() {
        // Setup mocks
        let f10 = HotKey::new(None, Code::F10);
        let fake_hot_key_registry =
            FakeHotKeyRegistry { registered_hot_keys: RefCell::new(vec![f10]), hot_keys_of_other_applications: vec![] };

        // Exercise
        let reregistration = reregister(
            &fake_hot_key_registry,
            Some(RequestedShortcut { shortcut: f10, shortcut_mode: ShortcutMode::PushToTalk }),
            Some(f10),
            RequestedShortcut { shortcut: f10, shortcut_mode: ShortcutMode::PressTwice },
        );

        // Verify
        assert_eq!(
            reregistration,
            Reregistration { registered_shortcut: Some(f10), shortcut_error: None, unregistration_error: None }
        );
    }

    #[test]
    fn a_shortcut_that_failed_is_not_registered_again_while_it_is_asked_for_unchanged() {
        // Setup mocks
        let f10 = HotKey::new(None, Code::F10);
        let fake_hot_key_registry =
            FakeHotKeyRegistry { registered_hot_keys: RefCell::new(vec![]), hot_keys_of_other_applications: vec![f10] };

        // Exercise
        let reregistration = reregister(
            &fake_hot_key_registry,
            Some(RequestedShortcut { shortcut: f10, shortcut_mode: ShortcutMode::PushToTalk }),
            None,
            RequestedShortcut { shortcut: f10, shortcut_mode: ShortcutMode::PushToTalk },
        );

        // Verify
        assert_eq!(
            reregistration,
            Reregistration { registered_shortcut: None, shortcut_error: None, unregistration_error: None }
        );
    }
}
