use crate::{CautionLevel, PixelRect};

/// A step that points at a target for the user to click.
///
/// The guidance model's implementation guarantees that the instruction is not
/// empty, that the caution level is not Scam, and that the target lies inside
/// the screenshot it was given for.
#[derive(Clone, Debug, PartialEq)]
pub struct ClickStep {
    pub instruction: String,
    pub detail: Option<String>,
    pub target: PixelRect,
    /// The step leads the user back after something unintended happened.
    pub recovery: bool,
    /// Doing the step achieves the request, with a result the user sees
    /// himself: the AI support session ends once he does it, without looking again.
    pub completes_request: bool,
    /// How much care the step deserves, when it does: Confirm or Danger,
    /// never Scam, since no step leads towards a scam. Its detail then warns
    /// why, and is spoken before the instruction.
    pub caution_level: Option<CautionLevel>,
}
