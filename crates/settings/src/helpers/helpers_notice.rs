/// What the helpers page says about the last thing that failed, or that the
/// user has to do again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HelpersNotice {
    /// The picture that the user picked cannot be read, or made small enough.
    PhotoUnreadable,
    SaveFailed,
    PairingFailed,
    /// The pairing code's 10 minutes ran out: the user generates a new one.
    PairingExpired,
    /// A wrong pairing code was typed, or the support app left before
    /// receiving the key: the user generates a new one.
    WrongPairingCode,
    RemoveFailed,
}
