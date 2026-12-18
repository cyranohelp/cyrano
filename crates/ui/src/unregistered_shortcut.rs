use std::sync::{Mutex, PoisonError};

use global_hotkey::hotkey::HotKey;

/// The shortcut last asked for, if it does not work. The registration, or
/// the binding, is the process's, made by its one `ShortcutListener`, so the
/// process keeps what became of it.
static UNREGISTERED_SHORTCUT: Mutex<Option<HotKey>> = Mutex::new(None);

/// The shortcut that the desktop app asked the system for, at the last
/// change of the configuration, if it does not work: on macOS and X11, when
/// it could not register it, as when another program holds its keys; under
/// Wayland, when the desktop did not bind it, as while its dialog asks the
/// user, after the user cancelled it, or when the desktop portal could not be
/// reached. The settings window says so beside it.
pub fn unregistered_shortcut() -> Option<HotKey> {
    *UNREGISTERED_SHORTCUT.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(crate) fn set_unregistered_shortcut(unregistered_shortcut: Option<HotKey>) {
    *UNREGISTERED_SHORTCUT.lock().unwrap_or_else(PoisonError::into_inner) = unregistered_shortcut;
}
