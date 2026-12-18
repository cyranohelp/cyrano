use serde::{Deserialize, Serialize};

use crate::Language;

/// Asks for a speech stream, on which the desktop app sends a text straight to
/// OpenAI and plays the audio that comes back.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct SpeechStreamRequest {
    /// The language of the text, which the server receives with the request;
    /// the stream itself speaks any of the desktop app's languages.
    pub language: Language,
}
