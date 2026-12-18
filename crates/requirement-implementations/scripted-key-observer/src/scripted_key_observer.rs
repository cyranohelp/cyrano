use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use cyrano_ai_support_session::{KeyObserver, RequirementError};

/// Reports how long ago the user last pressed a key, as the test last set
/// it: at first, never.
#[derive(Clone, Default)]
pub struct ScriptedKeyObserver {
    since_last_key_press: Arc<Mutex<Option<Duration>>>,
}

impl ScriptedKeyObserver {
    pub fn new() -> Self {
        ScriptedKeyObserver::default()
    }

    pub fn set_since_last_key_press(&self, since_last_key_press: Option<Duration>) {
        *self.since_last_key_press.lock().unwrap_or_else(PoisonError::into_inner) = since_last_key_press;
    }
}

impl KeyObserver for ScriptedKeyObserver {
    fn since_last_key_press(&self) -> Result<Option<Duration>, RequirementError> {
        Ok(*self.since_last_key_press.lock().unwrap_or_else(PoisonError::into_inner))
    }
}
