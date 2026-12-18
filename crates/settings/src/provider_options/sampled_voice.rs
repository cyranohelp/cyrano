use cyrano_configuration::{GeminiVoice, OpenAiVoice};

/// The voice of a voice sample, with the model that reads with it, by its
/// AI provider's name of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SampledVoice {
    OpenAi { speech_model: String, voice: OpenAiVoice },
    Gemini { speech_model: String, voice: GeminiVoice },
}
