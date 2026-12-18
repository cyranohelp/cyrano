use cyrano_configuration::Language;

use crate::{AccountProblem, AccountStatus};

/// The user's account, as the Account page uses it.
/// The entrypoint implements it with the cloud client, which the settings
/// window does not import. Every call but `signed_in_email` may take seconds:
/// the window makes them off its thread.
pub trait CloudAccount: Send + Sync {
    /// The email of the account signed in on this computer, without asking
    /// the server; `None` when signed out.
    fn signed_in_email(&self) -> Option<String>;

    /// Signs in through the browser, whose pages are in `language` where
    /// they have it, and returns once the user has finished there. A new
    /// sign-in ends one still waiting for the browser, which then fails.
    fn sign_in(&self, language: Language) -> Result<(), AccountProblem>;

    /// The account as the server has it now.
    fn account_status(&self) -> Result<AccountStatus, AccountProblem>;

    /// Redeems an invitation code, and gives the account with its new plan.
    fn redeem_invitation(&self, code: &str) -> Result<AccountStatus, AccountProblem>;

    /// Forgets the account on this computer.
    fn sign_out(&self) -> Result<(), AccountProblem>;
}
