use std::sync::{Arc, Mutex, PoisonError};

use cyrano_ai_support_session::{PixelPoint, PointerObserver, PointerSnapshot, RequirementError};

/// Reports the pointer that the test last set: at first at the origin, with
/// every button up. Once told to fail, every poll fails until the test sets
/// the pointer again.
#[derive(Clone)]
pub struct ScriptedPointerObserver {
    /// `None` while every poll fails.
    pointer_snapshot: Arc<Mutex<Option<PointerSnapshot>>>,
}

impl ScriptedPointerObserver {
    pub fn new() -> Self {
        ScriptedPointerObserver {
            pointer_snapshot: Arc::new(Mutex::new(Some(PointerSnapshot {
                position: PixelPoint { x: 0.0, y: 0.0 },
                primary_button_down: false,
                other_button_down: false,
                press_counts: None,
            }))),
        }
    }

    pub fn set(&self, pointer_snapshot: PointerSnapshot) {
        *self.pointer_snapshot.lock().unwrap_or_else(PoisonError::into_inner) = Some(pointer_snapshot);
    }

    /// Fails every poll from now on, as a system that hides the buttons
    /// does, until the test sets the pointer again.
    pub fn fail(&self) {
        *self.pointer_snapshot.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }
}

impl Default for ScriptedPointerObserver {
    fn default() -> Self {
        Self::new()
    }
}

impl PointerObserver for ScriptedPointerObserver {
    fn pointer(&self) -> Result<PointerSnapshot, RequirementError> {
        self.pointer_snapshot
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .ok_or_else(|| RequirementError::new("the scripted pointer observer fails"))
    }
}
