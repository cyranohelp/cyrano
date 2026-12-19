use crate::{Phase, Voice};

/// What `AiSupportSession` publishes, and the user interface draws.
#[derive(Clone, Debug, PartialEq)]
pub struct State {
    pub phase: Phase,
    pub voice: Voice,
    /// Whether a newer release waits for the user's yes, which the tray menu
    /// then offers to install, whatever the phase.
    pub update_waiting: bool,
}
