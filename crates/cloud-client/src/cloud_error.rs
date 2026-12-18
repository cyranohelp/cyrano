use std::fmt;

/// Why a call to Cyrano's server or sign-in pages failed, as far as its
/// callers act on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CloudError {
    /// No account is signed in, or its sign-in has expired: sign in again.
    SignedOut,
    /// The account's family has no plan: redeem an invitation first.
    NoPlan,
    /// The family has used its allowance for this month.
    AllowanceExhausted,
    /// What was asked for does not exist, such as an invitation code.
    NotFound,
    /// The guidance model no longer keeps the response that a guidance query
    /// continues, as after the conversation ended.
    ConversationExpired,
    /// The server no longer serves this version of the desktop app: the user must
    /// update Cyrano.
    DesktopAppOutdated,
    /// Anything else, such as no network or a failure behind the server. The
    /// message is for the developer.
    Other(String),
}

impl fmt::Display for CloudError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CloudError::SignedOut => formatter.write_str("no account is signed in"),
            CloudError::NoPlan => formatter.write_str("the account has no plan"),
            CloudError::AllowanceExhausted => formatter.write_str("this month's allowance is used up"),
            CloudError::NotFound => formatter.write_str("not found"),
            CloudError::ConversationExpired => {
                formatter.write_str("the guidance model no longer keeps the conversation")
            }
            CloudError::DesktopAppOutdated => {
                formatter.write_str("the server no longer serves this version of the desktop app")
            }
            CloudError::Other(message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for CloudError {}
