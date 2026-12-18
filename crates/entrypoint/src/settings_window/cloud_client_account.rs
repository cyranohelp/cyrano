use std::sync::Arc;

use cyrano_cloud_client::{Account, CloudClient, CloudError, Plan};
use cyrano_configuration::Language;
use cyrano_settings::{AccountPlan, AccountProblem, AccountStatus, CloudAccount};

use crate::languages::cloud_language;

/// The settings window's account, made of the cloud client.
pub(crate) struct CloudClientAccount {
    cloud_client: Arc<CloudClient>,
}

impl CloudClientAccount {
    pub(crate) fn new(cloud_client: Arc<CloudClient>) -> Self {
        CloudClientAccount { cloud_client }
    }
}

impl CloudAccount for CloudClientAccount {
    fn signed_in_email(&self) -> Option<String> {
        self.cloud_client.signed_in_email().unwrap_or_else(|cloud_error| {
            eprintln!("cyrano: the account: {cloud_error}");
            None
        })
    }

    fn sign_in(&self, language: Language) -> Result<(), AccountProblem> {
        self.cloud_client.sign_in(cloud_language(language)).map(|_email| ()).map_err(account_problem)
    }

    fn account_status(&self) -> Result<AccountStatus, AccountProblem> {
        self.cloud_client.account().map(account_status).map_err(account_problem)
    }

    fn redeem_invitation(&self, code: &str) -> Result<AccountStatus, AccountProblem> {
        self.cloud_client.redeem_invitation(code).map(account_status).map_err(|cloud_error| match cloud_error {
            CloudError::NotFound => AccountProblem::UnknownInvitation,
            other_cloud_error @ (CloudError::SignedOut
            | CloudError::NoPlan
            | CloudError::AllowanceExhausted
            | CloudError::DesktopAppOutdated
            | CloudError::ConversationExpired
            | CloudError::Other(_)) => account_problem(other_cloud_error),
        })
    }

    fn sign_out(&self) -> Result<(), AccountProblem> {
        self.cloud_client.sign_out().map_err(account_problem)
    }
}

fn account_status(account: Account) -> AccountStatus {
    AccountStatus {
        email: account.email,
        plan: match account.plan {
            Plan::None => AccountPlan::None,
            Plan::Beta => AccountPlan::Beta,
        },
        allowance_micro_usd: account.allowance_micro_usd,
        usage_micro_usd: account.usage_micro_usd,
    }
}

fn account_problem(cloud_error: CloudError) -> AccountProblem {
    match cloud_error {
        CloudError::SignedOut => AccountProblem::SignedOut,
        CloudError::DesktopAppOutdated => AccountProblem::DesktopAppOutdated,
        CloudError::NoPlan
        | CloudError::AllowanceExhausted
        | CloudError::NotFound
        | CloudError::ConversationExpired
        | CloudError::Other(_) => AccountProblem::Failed(cloud_error.to_string()),
    }
}
