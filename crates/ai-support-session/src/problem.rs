/// What stopped the AI support session, as the user must know it to fix it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    /// The family has used this month's allowance: the desktop app works again
    /// next month.
    AllowanceExhausted,
    /// Cyrano's server no longer serves this version of the desktop app: the user
    /// must install the new one.
    DesktopAppOutdated,
    /// The account's sign-in has expired or was revoked: the user must sign
    /// in again in the settings window.
    SignedOut,
    /// The account's family has no plan, as when it lost it while the desktop app
    /// ran: the user must redeem an invitation code in the settings window.
    NoPlan,
    /// The guidance model no longer keeps the AI support session's conversation, as
    /// after the AI support session sat idle too long: the user must ask again, in a new
    /// AI support session.
    ConversationExpired,
    /// The AI provider refused the user's provider key, or its account has
    /// no credit left: the user must check the key in the settings window,
    /// or their credit with the provider.
    ProviderKeyRefused,
    /// The AI provider refused the reasoning level for the guidance model,
    /// which does not have it: the user must choose another in the settings
    /// window.
    ReasoningLevelRefused,
    /// The user did not let the desktop app see the screen, as when he
    /// cancelled the system's dialog: trying again asks again.
    ScreenNotShared,
    /// The user let the desktop app see another screen than the one that
    /// it covers: trying again asks again, for the one where it is.
    OtherScreenShared,
    /// The guidance model, the speech recognizer, the microphone or the
    /// screen failed otherwise, such as without a network: trying again may
    /// work.
    Other,
}
