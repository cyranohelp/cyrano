/// What the account's family may use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccountPlan {
    /// No plan yet: Cyrano cannot help until an invitation is redeemed.
    None,
    /// The private beta.
    Beta,
}
