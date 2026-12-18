use cyrano_websocket::ConnectFailure;

/// Why a transcription stream failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum StreamFailure {
    /// Gemini refused the provider key: it is wrong or revoked, or its
    /// account has no credit left.
    CredentialRefused,
    /// Anything else, with a message for the developer.
    Other(String),
}

impl From<ConnectFailure> for StreamFailure {
    fn from(connect_failure: ConnectFailure) -> Self {
        match connect_failure {
            ConnectFailure::CredentialRefused => Self::CredentialRefused,
            ConnectFailure::Other(message) => Self::Other(message),
        }
    }
}
