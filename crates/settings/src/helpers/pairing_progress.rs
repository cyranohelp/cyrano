/// Where a pairing has got to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PairingProgress {
    /// Opening a nameplate on the relay server.
    Connecting,
    /// The pairing code to show, as `482 913 075`.
    PairingCodeShown { pairing_code: String },
    /// The support app received the key: the entrypoint has saved it, and
    /// when the helper received it.
    KeyReceived,
    /// The pairing code's 10 minutes ran out: the user asks for a pairing
    /// code again.
    Expired,
    /// A wrong pairing code was typed in the support app, or the support app
    /// left before receiving the key, which the desktop app cannot tell
    /// apart: either ends the pairing, and the user asks for a pairing code
    /// again.
    WrongPairingCode,
    /// The relay server could not be reached, or the pairing failed.
    Failed,
}
