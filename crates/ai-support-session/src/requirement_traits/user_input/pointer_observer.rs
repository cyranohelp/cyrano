use crate::{PointerSnapshot, RequirementError};

/// Reads the global pointer position and its buttons' states, which the AI
/// support session polls to see the user's clicks anywhere on the screen.
pub trait PointerObserver: Send {
    fn pointer(&self) -> Result<PointerSnapshot, RequirementError>;
}
