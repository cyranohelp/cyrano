use cyrano_configuration::Language;

use crate::SampledVoice;

/// A sentence to read aloud in a voice of an AI provider, so that the user
/// hears the voice before saving it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VoiceSample {
    /// The key in the field, which may not be saved yet.
    pub provider_key: String,
    pub sampled_voice: SampledVoice,
    pub sentence: &'static str,
    /// The sentence's language: the window's.
    pub language: Language,
}
