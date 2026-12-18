use serde::{Deserialize, Serialize};

use crate::KeyedAiProvider;

/// Who answers the guidance model's queries, transcribes the user's speech
/// and reads aloud.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub enum AiProvider {
    /// Cyrano: the user signs in, and Cyrano's server reaches OpenAI with
    /// Cyrano's key. Not offered until Cyrano's service opens: see
    /// [`ConfigurationFile::load`](crate::ConfigurationFile::load).
    #[serde(rename = "cyrano")]
    Cyrano,
    /// OpenAI, reached directly with the user's provider key.
    #[default]
    #[serde(rename = "openai")]
    OpenAi,
    /// Google's Gemini, reached directly with the user's provider key.
    #[serde(rename = "gemini")]
    Gemini,
}

impl AiProvider {
    /// The provider whose key the user enters, or none for Cyrano.
    pub fn keyed(self) -> Option<KeyedAiProvider> {
        match self {
            AiProvider::Cyrano => None,
            AiProvider::OpenAi => Some(KeyedAiProvider::OpenAi),
            AiProvider::Gemini => Some(KeyedAiProvider::Gemini),
        }
    }
}
