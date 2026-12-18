use std::fmt;

/// Why opening a WebSocket failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConnectFailure {
    /// The server answered the handshake with HTTP 401 or 403: it refused
    /// the credential, which is wrong, revoked, or of an account with no
    /// credit left.
    CredentialRefused,
    /// Anything else, with a message for the developer.
    Other(String),
}

impl fmt::Display for ConnectFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CredentialRefused => formatter.write_str("the server refused the credential"),
            Self::Other(message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for ConnectFailure {}
