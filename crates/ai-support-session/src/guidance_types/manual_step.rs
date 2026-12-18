use crate::CautionLevel;

/// A step with nothing to click, which ends when the user says he has done it.
///
/// The guidance model's implementation guarantees that the instruction is not
/// empty and that the caution level is not Scam.
#[derive(Clone, Debug, PartialEq)]
pub struct ManualStep {
    pub instruction: String,
    pub detail: Option<String>,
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
