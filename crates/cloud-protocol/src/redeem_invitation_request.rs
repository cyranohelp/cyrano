use serde::{Deserialize, Serialize};

/// Redeems an invitation code for the signed-in user's family. An unknown or
/// used-up code answers [`ErrorCode::NotFound`](crate::ErrorCode::NotFound).
/// Redeeming a code again for the same family changes nothing: it succeeds
/// while the family has the beta plan, and is unknown once it lost it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RedeemInvitationRequest {
    pub code: String,
}
