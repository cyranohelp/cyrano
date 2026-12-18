use std::fmt;

/// Why a pairing failed. Every failure ends it: the support app closes the
/// nameplate, and the user asks the desktop app for a new pairing code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PairingError {
    /// The other side's share or box does not match this side's password:
    /// the helper typed another code, or someone else joined the
    /// nameplate.
    WrongPairingCode,
    /// A payload came at a step that does not expect it.
    UnexpectedStep,
    /// A payload is not one of pairing's.
    InvalidPayload(String),
}

impl fmt::Display for PairingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WrongPairingCode => formatter.write_str("the pairing code is wrong"),
            Self::UnexpectedStep => formatter.write_str("the pairing payload came at an unexpected step"),
            Self::InvalidPayload(reason) => write!(formatter, "the pairing payload is invalid: {reason}"),
        }
    }
}

impl std::error::Error for PairingError {}
