use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use cyrano_ai_support_session::Clock;

/// A clock that starts at zero and moves only when the test advances it.
#[derive(Clone, Default)]
pub struct ScriptedClock {
    now: Arc<Mutex<Duration>>,
}

impl ScriptedClock {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn advance(&self, duration: Duration) {
        *self.now.lock().unwrap_or_else(PoisonError::into_inner) += duration;
    }
}

impl Clock for ScriptedClock {
    fn now(&self) -> Duration {
        *self.now.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
