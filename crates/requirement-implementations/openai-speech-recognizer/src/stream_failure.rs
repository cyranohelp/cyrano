use cyrano_websocket::ConnectFailure;

/// Why a transcription stream failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum StreamFailure {
    /// OpenAI refused the credential: the user's provider key is wrong or
    /// revoked, or its account has no credit left, or Cyrano's client secret
    /// expired.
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
