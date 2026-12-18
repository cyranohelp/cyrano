use serde::{Deserialize, Serialize};

use crate::Plan;

/// The signed-in user's account: their family's plan and what the family
/// has used of it in the current calendar month, in UTC.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct Account {
    pub email: String,
    pub plan: Plan,
    /// The month the allowance and the usage are for, as `"2026-12"`.
    pub period: String,
    /// What the plan allows each month, in micro-USD.
    pub allowance_micro_usd: u64,
    /// What the family has used this month, in micro-USD. It can exceed the
    /// allowance.
    pub usage_micro_usd: u64,
}
