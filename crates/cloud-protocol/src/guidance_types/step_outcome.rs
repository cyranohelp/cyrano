use serde::{Deserialize, Serialize};

/// What the user did after a step was given.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum StepOutcome {
    ClickedInsideTarget,
    /// Sent only by the desktop apps of 0.6.0 and earlier, which looked again
    /// after a click away from a click step's target: a later one ends the AI
    /// support session there instead. The server still accepts it from them,
    /// as the protocol snapshot of 0.6.0 requires; remove it once the snapshot
    /// is of a release that never sends it.
    ClickedOutsideTarget,
    /// The user pressed the button that says they did the step.
    PressedNext,
}
