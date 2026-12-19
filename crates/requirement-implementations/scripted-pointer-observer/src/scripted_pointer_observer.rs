use std::sync::{Arc, Mutex, PoisonError};

use cyrano_ai_support_session::{PixelPoint, PointerObserver, PointerSnapshot, RequirementError};

/// Reports the pointer that the test last set: at first at the origin, with
/// every button up.
#[derive(Clone)]
pub struct ScriptedPointerObserver {
    pointer_snapshot: Arc<Mutex<PointerSnapshot>>,
}

impl ScriptedPointerObserver {
    pub fn new() -> Self {
        ScriptedPointerObserver {
            pointer_snapshot: Arc::new(Mutex::new(PointerSnapshot {
                position: PixelPoint { x: 0.0, y: 0.0 },
                primary_button_down: false,
                other_button_down: false,
                press_counts: None,
            })),
        }
    }

    pub fn set(&self, pointer_snapshot: PointerSnapshot) {
        *self.pointer_snapshot.lock().unwrap_or_else(PoisonError::into_inner) = pointer_snapshot;
    }
}

impl Default for ScriptedPointerObserver {
    fn default() -> Self {
        Self::new()
    }
}

impl PointerObserver for ScriptedPointerObserver {
    fn pointer(&self) -> Result<PointerSnapshot, RequirementError> {
        Ok(*self.pointer_snapshot.lock().unwrap_or_else(PoisonError::into_inner))
    }
}
