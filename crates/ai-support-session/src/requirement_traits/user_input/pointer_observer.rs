use crate::{PointerSnapshot, RequirementError};

/// Reads the global pointer position and its buttons' states, which the AI
/// support session polls to see the user's clicks anywhere on the screen.
///
/// An implementation fails its poll while it cannot see the buttons, rather
/// than report them all up: the AI support session takes polls that keep
/// failing for clicks that it cannot see, and ends a click step with the
/// next button instead, while buttons reported up would leave the step
/// waiting for a click that it never sees. Each implementation says where
/// it cannot know.
pub trait PointerObserver: Send {
    fn pointer(&self) -> Result<PointerSnapshot, RequirementError>;
}
