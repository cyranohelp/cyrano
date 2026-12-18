use std::sync::Arc;

use crate::{StartAtLogin, StartAtLoginProblem};

/// Whether the system starts the desktop app at login, as the window edits it.
#[derive(Clone)]
pub(crate) struct StartAtLoginField {
    start_at_login: Arc<dyn StartAtLogin>,
    pub(crate) enabled: bool,
    /// What the system holds, which saving changes only when it differs.
    saved_enabled: bool,
}

impl PartialEq for StartAtLoginField {
    /// Every copy of the form reaches the same system.
    fn eq(&self, other: &StartAtLoginField) -> bool {
        self.enabled == other.enabled && self.saved_enabled == other.saved_enabled
    }
}

impl StartAtLoginField {
    /// The field of what `start_at_login` holds now, or `None` when the system
    /// could not tell. The window then neither shows nor saves it, so that
    /// saving never changes what it has not read.
    pub(crate) fn read(start_at_login: Arc<dyn StartAtLogin>) -> Option<StartAtLoginField> {
        let enabled = start_at_login
            .is_enabled()
            .map_err(|problem| eprintln!("cyrano: the settings: start at login: {problem}"))
            .ok()?;
        Some(StartAtLoginField { start_at_login, enabled, saved_enabled: enabled })
    }

    /// Changes what the system holds, when the field changed.
    pub(crate) fn save(&mut self) -> Result<(), StartAtLoginProblem> {
        if self.enabled == self.saved_enabled {
            return Ok(());
        }
        self.start_at_login.set_enabled(self.enabled)?;
        self.saved_enabled = self.enabled;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    /// A system that holds start at login in memory, refusing every change
    /// when `refusal` is set, and records the changes it was asked for.
    struct RecordingStartAtLogin {
        enabled: Result<bool, String>,
        refusal: Option<StartAtLoginProblem>,
        requested_changes: Mutex<Vec<bool>>,
    }

    impl RecordingStartAtLogin {
        fn new(enabled: Result<bool, String>, refusal: Option<StartAtLoginProblem>) -> Arc<RecordingStartAtLogin> {
            Arc::new(RecordingStartAtLogin { enabled, refusal, requested_changes: Mutex::new(Vec::new()) })
        }

        fn requested_changes(&self) -> Vec<bool> {
            self.requested_changes.lock().unwrap().clone()
        }
    }

    impl StartAtLogin for RecordingStartAtLogin {
        fn is_enabled(&self) -> Result<bool, String> {
            self.enabled.clone()
        }

        fn set_enabled(&self, enabled: bool) -> Result<(), StartAtLoginProblem> {
            self.requested_changes.lock().unwrap().push(enabled);
            match &self.refusal {
                Some(refusal) => Err(refusal.clone()),
                None => Ok(()),
            }
        }
    }

    #[test]
    fn the_field_shows_what_the_system_holds() {
        // Setup SUT
        let start_at_login = RecordingStartAtLogin::new(Ok(false), None);

        // Exercise
        let start_at_login_field = StartAtLoginField::read(start_at_login).unwrap();

        // Verify
        assert!(!start_at_login_field.enabled);
    }

    #[test]
    fn a_system_that_cannot_tell_gives_no_field() {
        // Setup SUT
        let start_at_login = RecordingStartAtLogin::new(Err("unreadable".to_string()), None);

        // Exercise
        let start_at_login_field = StartAtLoginField::read(start_at_login);

        // Verify
        assert!(start_at_login_field.is_none());
    }

    #[test]
    fn saving_a_switched_off_field_turns_start_at_login_off() {
        // Setup SUT
        let start_at_login = RecordingStartAtLogin::new(Ok(true), None);
        let mut start_at_login_field = StartAtLoginField::read(start_at_login.clone()).unwrap();

        // Exercise
        start_at_login_field.enabled = false;
        start_at_login_field.save().unwrap();

        // Verify
        assert_eq!(start_at_login.requested_changes(), vec![false]);
    }

    #[test]
    fn saving_an_unchanged_field_leaves_the_system_alone() {
        // Setup SUT
        let start_at_login = RecordingStartAtLogin::new(Ok(true), None);
        let mut start_at_login_field = StartAtLoginField::read(start_at_login.clone()).unwrap();

        // Exercise
        start_at_login_field.save().unwrap();

        // Verify
        assert_eq!(start_at_login.requested_changes(), Vec::<bool>::new());
    }

    #[test]
    fn saving_a_field_switched_back_to_what_the_system_holds_leaves_the_system_alone() {
        // Setup SUT
        let start_at_login = RecordingStartAtLogin::new(Ok(true), None);
        let mut start_at_login_field = StartAtLoginField::read(start_at_login.clone()).unwrap();

        // Exercise
        start_at_login_field.enabled = false;
        start_at_login_field.enabled = true;
        start_at_login_field.save().unwrap();

        // Verify
        assert_eq!(start_at_login.requested_changes(), Vec::<bool>::new());
    }

    #[test]
    fn a_change_that_the_system_refused_is_asked_for_again_at_the_next_save() {
        // Setup SUT
        let start_at_login = RecordingStartAtLogin::new(
            Ok(true),
            Some(StartAtLoginProblem::Other("Operation not permitted".to_string())),
        );
        let mut start_at_login_field = StartAtLoginField::read(start_at_login.clone()).unwrap();

        // Exercise
        start_at_login_field.enabled = false;
        let _ = start_at_login_field.save();
        let _ = start_at_login_field.save();

        // Verify
        assert_eq!(start_at_login.requested_changes(), vec![false, false]);
    }
}
