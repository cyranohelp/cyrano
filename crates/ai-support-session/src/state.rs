use crate::{Phase, Voice};

/// What `AiSupportSession` publishes, and the user interface draws.
#[derive(Clone, Debug, PartialEq)]
pub struct State {
    pub phase: Phase,
    pub voice: Voice,
}
