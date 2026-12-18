/// Why an account operation failed, as far as the Account page tells the
/// user apart.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AccountProblem {
    /// No account is signed in, or its sign-in has expired.
    SignedOut,
    /// The invitation code does not exist, or is used up.
    UnknownInvitation,
    /// The server no longer serves this version of the desktop app.
    DesktopAppOutdated,
    /// Anything else, such as no network. The message is for the developer.
    Failed(String),
}
