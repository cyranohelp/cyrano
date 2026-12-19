use std::sync::{Arc, Mutex, PoisonError};

use cyrano_ai_support_session::UpdateInstaller;

/// Reports whether an update waits for the user's yes, as the test last set
/// it, at first not, and records how many times it was installed, which
/// ends the wait, as Sparkle's does, until the test sets another.
#[derive(Clone, Default)]
pub struct ScriptedUpdateInstaller {
    script: Arc<Mutex<Script>>,
}

#[derive(Default)]
struct Script {
    update_waiting: bool,
    installs: u32,
}

impl ScriptedUpdateInstaller {
    pub fn new() -> Self {
        ScriptedUpdateInstaller::default()
    }

    pub fn set_update_waiting(&self, update_waiting: bool) {
        self.script().update_waiting = update_waiting;
    }

    /// How many times the waiting update was installed.
    pub fn installs(&self) -> u32 {
        self.script().installs
    }

    fn script(&self) -> std::sync::MutexGuard<'_, Script> {
        self.script.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl UpdateInstaller for ScriptedUpdateInstaller {
    fn has_waiting_update(&self) -> bool {
        self.script().update_waiting
    }

    fn install(&self) {
        let mut script = self.script();
        script.update_waiting = false;
        script.installs += 1;
    }
}
