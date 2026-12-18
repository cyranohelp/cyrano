use std::sync::Arc;

use cyrano_configuration::Language;
use eframe::egui::Context;

use crate::background_call::BackgroundCall;
use crate::{AccountProblem, AccountStatus, CloudAccount};

/// What the Account page knows of the account.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum AccountKnowledge {
    SignedOut,
    /// Signed in on this computer, while the server is asked.
    Checking {
        email: String,
    },
    SignedIn(AccountStatus),
    /// Signed in on this computer, but the server could not be asked.
    Unreachable {
        email: String,
    },
    /// Signed in on this computer, but the server no longer serves this
    /// version of the desktop app.
    Outdated {
        email: String,
    },
}

/// An operation on the account, run in the background.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AccountOperation {
    CheckStatus,
    SignIn,
    Redeem,
    SignOut,
}

/// What the page says about the last operation that failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AccountNotice {
    SignInFailed,
    UnknownInvitation,
    Unreachable,
    DesktopAppOutdated,
}

/// The ended operation's account: `None` when signed out.
type AccountResult = Result<Option<AccountStatus>, AccountProblem>;

/// The Account page's state, and the operations it runs.
pub(crate) struct AccountState {
    cloud_account: Arc<dyn CloudAccount>,
    pub(crate) knowledge: AccountKnowledge,
    pub(crate) running: Option<(AccountOperation, BackgroundCall<AccountResult>)>,
    pub(crate) notice: Option<AccountNotice>,
    pub(crate) invitation_code: String,
}

impl AccountState {
    /// Starts asking the server about an account signed in on this computer.
    pub(crate) fn new(context: &Context, cloud_account: Arc<dyn CloudAccount>) -> AccountState {
        let mut account_state = AccountState {
            knowledge: AccountKnowledge::SignedOut,
            cloud_account,
            running: None,
            notice: None,
            invitation_code: String::new(),
        };
        account_state.check_status(context);
        account_state
    }

    pub(crate) fn running_operation(&self) -> Option<AccountOperation> {
        self.running.as_ref().map(|(account_operation, _)| *account_operation)
    }

    pub(crate) fn check_status(&mut self, context: &Context) {
        match self.cloud_account.signed_in_email() {
            Some(email) => {
                self.knowledge = AccountKnowledge::Checking { email };
                self.start(context, AccountOperation::CheckStatus, |cloud_account| {
                    cloud_account.account_status().map(Some)
                });
            }
            None => self.knowledge = AccountKnowledge::SignedOut,
        }
    }

    /// Starts a sign-in. One still waiting for the browser ends, and its
    /// result, a failure, is dropped with its call.
    pub(crate) fn sign_in(&mut self, context: &Context, language: Language) {
        self.start(context, AccountOperation::SignIn, move |cloud_account| {
            cloud_account.sign_in(language)?;
            cloud_account.account_status().map(Some)
        });
    }

    pub(crate) fn redeem(&mut self, context: &Context) {
        let code = self.invitation_code.trim().to_string();
        if code.is_empty() {
            return;
        }
        self.start(context, AccountOperation::Redeem, move |cloud_account| {
            cloud_account.redeem_invitation(&code).map(Some)
        });
    }

    pub(crate) fn sign_out(&mut self, context: &Context) {
        self.start(context, AccountOperation::SignOut, |cloud_account| cloud_account.sign_out().map(|()| None));
    }

    /// Applies the result of the operation that has ended, if one has.
    pub(crate) fn update(&mut self) {
        let Some((account_operation, background_call)) = &self.running else {
            return;
        };
        let account_operation = *account_operation;
        let Some(account_result) = background_call.result() else {
            return;
        };
        self.running = None;
        let account_result =
            account_result.unwrap_or_else(|| Err(AccountProblem::Failed("the operation stopped".to_string())));
        self.notice = None;
        match account_result {
            Ok(Some(account_status)) => {
                if account_operation == AccountOperation::Redeem {
                    self.invitation_code.clear();
                }
                self.knowledge = AccountKnowledge::SignedIn(account_status);
            }
            Ok(None) | Err(AccountProblem::SignedOut) => self.knowledge = AccountKnowledge::SignedOut,
            Err(AccountProblem::UnknownInvitation) => self.notice = Some(AccountNotice::UnknownInvitation),
            Err(AccountProblem::DesktopAppOutdated) => self.outdate(),
            Err(AccountProblem::Failed(message)) => self.fail(account_operation, &message),
        }
    }

    /// After the server refused this version of the desktop app: the account
    /// stays as it was on this computer, and the page asks to update.
    fn outdate(&mut self) {
        self.knowledge = match self.cloud_account.signed_in_email() {
            Some(email) => AccountKnowledge::Outdated { email },
            None => AccountKnowledge::SignedOut,
        };
        self.notice = Some(AccountNotice::DesktopAppOutdated);
    }

    /// After a failure that is not the user's: the account stays as it was
    /// on this computer, and the page says what could not be done.
    fn fail(&mut self, account_operation: AccountOperation, message: &str) {
        eprintln!("cyrano: the account: {message}");
        match (self.cloud_account.signed_in_email(), account_operation) {
            (None, AccountOperation::SignIn) => {
                self.knowledge = AccountKnowledge::SignedOut;
                self.notice = Some(AccountNotice::SignInFailed);
            }
            (None, AccountOperation::CheckStatus | AccountOperation::Redeem | AccountOperation::SignOut) => {
                self.knowledge = AccountKnowledge::SignedOut;
            }
            (Some(email), AccountOperation::CheckStatus | AccountOperation::SignIn) => {
                self.knowledge = AccountKnowledge::Unreachable { email };
                self.notice = Some(AccountNotice::Unreachable);
            }
            (Some(_), AccountOperation::Redeem | AccountOperation::SignOut) => {
                self.notice = Some(AccountNotice::Unreachable);
            }
        }
    }

    fn start(
        &mut self,
        context: &Context,
        account_operation: AccountOperation,
        work: impl FnOnce(&dyn CloudAccount) -> AccountResult + Send + 'static,
    ) {
        let cloud_account = Arc::clone(&self.cloud_account);
        self.notice = None;
        self.running = Some((account_operation, BackgroundCall::start(context, move || work(cloud_account.as_ref()))));
    }
}
