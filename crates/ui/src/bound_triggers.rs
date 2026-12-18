use std::sync::{Mutex, PoisonError};

/// The trigger last bound, which the process's one shortcut listener keeps
/// for the settings window, as it keeps the unregistered shortcuts.
static BOUND_TRIGGERS: Mutex<BoundTriggers> = Mutex::new(BoundTriggers { shortcut: None });

/// The trigger that the desktop bound the shortcut to, under Wayland, where
/// the desktop app only proposes it, as GNOME describes it, in the language
/// of the desktop session: shown as it is, since the user may have chosen any
/// trigger in GNOME's dialog or Settings. It is `None` while it is not bound,
/// and always on X11 and macOS, where the desktop app registers the
/// configured one itself.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BoundTriggers {
    pub shortcut: Option<String>,
}

impl BoundTriggers {
    /// Those of the desktop app's shortcut listener, as they stand now: the
    /// settings window shows them in place of the configured shortcut.
    pub fn of_the_desktop_app() -> BoundTriggers {
        BOUND_TRIGGERS.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    pub(crate) fn keep_for_the_settings_window(self) {
        *BOUND_TRIGGERS.lock().unwrap_or_else(PoisonError::into_inner) = self;
    }
}
