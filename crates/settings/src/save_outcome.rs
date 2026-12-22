use crate::text::SettingsText;

/// How saving the form went, which the settings window's save bar and the
/// setup wizard's footer say.
pub(crate) enum SaveOutcome {
    Saved,
    InvalidShortcut,
    /// No autostart entry runs the desktop app, to start it at login.
    NoAutostartEntry,
    /// No value of the run key runs the desktop app, to start it at login.
    NoRunValue,
    /// The user must switch Cyrano on in System Settings' login items.
    RequiresSystemApproval,
    /// A file could not be written. The message is the system's.
    Failed(String),
}

impl SaveOutcome {
    /// What the save bar and the wizard's footer say of a save that failed,
    /// or `None` for one that did not.
    pub(crate) fn failure_message(&self, text: &SettingsText) -> Option<String> {
        match self {
            SaveOutcome::Saved => None,
            SaveOutcome::InvalidShortcut => Some(format!("{} {}", text.not_saved, text.invalid_shortcut)),
            SaveOutcome::NoAutostartEntry => Some(format!("{} {}", text.not_saved, text.no_autostart_entry)),
            SaveOutcome::NoRunValue => Some(format!("{} {}", text.not_saved, text.no_run_value)),
            SaveOutcome::RequiresSystemApproval => {
                Some(format!("{} {}", text.not_saved, text.switch_on_in_login_items))
            }
            SaveOutcome::Failed(message) => Some(format!("{} {message}", text.not_saved)),
        }
    }
}
