use std::fmt;

/// A requirement implementation failed. Trying again cannot fix the first
/// seven: only the user can, or a new AI support session. Trying again fixes
/// the two of the screen only if the user then answers the system's dialog
/// otherwise.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RequirementError {
    /// The family has used this month's allowance.
    AllowanceExhausted,
    /// Cyrano's server no longer serves this version of the desktop app.
    DesktopAppOutdated,
    /// No account is signed in, or its sign-in has expired or was revoked.
    SignedOut,
    /// The account's family has no plan.
    NoPlan,
    /// The guidance model no longer keeps the AI support session's conversation, as
    /// after the AI support session sat idle too long.
    ConversationExpired,
    /// The AI provider refused the user's provider key: it is wrong or
    /// revoked, or its account has no credit left.
    ProviderKeyRefused,
    /// The AI provider refused the configured reasoning level for the
    /// guidance model, which does not have it.
    ReasoningLevelRefused,
    /// The user did not let the desktop app see the screen, as when he
    /// cancelled the dialog of the screen cast portal under Wayland.
    ScreenNotShared,
    /// The user let the desktop app see another screen than the primary
    /// display, which the overlay covers, as in the screen cast portal's
    /// dialog under Wayland.
    OtherScreenShared,
    /// Anything else, such as no network, which trying again may fix. The
    /// message is for the developer.
    Other(String),
}

impl RequirementError {
    /// A failure that trying again may fix, with a message for the developer.
    pub fn new(message: impl Into<String>) -> Self {
        RequirementError::Other(message.into())
    }
}

impl fmt::Display for RequirementError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RequirementError::AllowanceExhausted => formatter.write_str("this month's allowance is used up"),
            RequirementError::DesktopAppOutdated => {
                formatter.write_str("the server no longer serves this version of the desktop app")
            }
            RequirementError::SignedOut => formatter.write_str("no account is signed in"),
            RequirementError::NoPlan => formatter.write_str("the account has no plan"),
            RequirementError::ConversationExpired => {
                formatter.write_str("the guidance model no longer keeps the conversation")
            }
            RequirementError::ProviderKeyRefused => formatter.write_str("the AI provider refused the provider key"),
            RequirementError::ReasoningLevelRefused => {
                formatter.write_str("the AI provider refused the reasoning level for the guidance model")
            }
            RequirementError::ScreenNotShared => formatter.write_str("the user did not share the screen"),
            RequirementError::OtherScreenShared => {
                formatter.write_str("the user shared another screen than the primary display")
            }
            RequirementError::Other(message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for RequirementError {}
