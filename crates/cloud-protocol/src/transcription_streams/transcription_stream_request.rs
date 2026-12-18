use serde::{Deserialize, Serialize};

use crate::Language;

/// Asks for a transcription stream, on which the desktop app streams the
/// microphone straight to OpenAI while the user speaks.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct TranscriptionStreamRequest {
    /// The desktop app's language, which the server receives with the request;
    /// the stream itself hears any of the desktop app's languages.
    pub language: Language,
}
