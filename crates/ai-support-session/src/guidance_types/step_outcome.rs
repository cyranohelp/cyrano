/// What the user did after a step was given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepOutcome {
    /// The user clicked on the click step's target, or near it.
    ClickedInsideTarget,
    PressedNext,
}
