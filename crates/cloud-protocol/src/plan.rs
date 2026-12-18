use serde::{Deserialize, Serialize};

/// What a family may use. The allowance of each plan is in
/// [`Account::allowance_micro_usd`](crate::Account::allowance_micro_usd).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum Plan {
    /// No plan yet: guidance, transcription and speech answer
    /// [`ErrorCode::NoPlan`](crate::ErrorCode::NoPlan).
    None,
    /// The private beta, entered by redeeming an invitation code.
    Beta,
}
