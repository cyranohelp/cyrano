use std::sync::{Arc, Mutex, PoisonError};

use cyrano_ai_support_session::{Microphone, Recording, RequirementError};

use crate::scripted_recording::ScriptedRecording;

/// Every recording reports the scripted levels, one per poll, then silence.
#[derive(Clone, Default)]
pub struct ScriptedMicrophone {
    script: Arc<Mutex<Script>>,
}

#[derive(Default)]
struct Script {
    levels: Vec<f32>,
    failure: Option<String>,
    recordings_started: usize,
}

impl ScriptedMicrophone {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_levels(&self, levels: Vec<f32>) {
        self.lock_script().levels = levels;
    }

    /// Makes every later recording fail to start.
    pub fn fail_with(&self, message: &str) {
        self.lock_script().failure = Some(message.to_string());
    }

    pub fn recordings_started(&self) -> usize {
        self.lock_script().recordings_started
    }

    fn lock_script(&self) -> std::sync::MutexGuard<'_, Script> {
        self.script.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Microphone for ScriptedMicrophone {
    fn start_recording(&self) -> Result<Box<dyn Recording>, RequirementError> {
        let mut script = self.lock_script();
        if let Some(failure) = &script.failure {
            return Err(RequirementError::new(failure.clone()));
        }
        script.recordings_started += 1;
        Ok(Box::new(ScriptedRecording::new(script.levels.clone())))
    }
}
