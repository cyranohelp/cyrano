use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The tokens that one speech stream used, as OpenAI's `response.done`
/// reported them, sent once the stream has ended, even when its answer
/// failed.
///
/// The output's tokens are together at most
/// [`SpeechStream::MAXIMUM_OUTPUT_TOKENS`](crate::SpeechStream::MAXIMUM_OUTPUT_TOKENS).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct SpeechStreamUsage {
    /// The [`SpeechStream`](crate::SpeechStream)'s `id`.
    pub stream_id: Uuid,
    /// The instructions and the text, all of them text.
    pub input_tokens: u32,
    /// The text of the answer, its reasoning included.
    pub output_text_tokens: u32,
    pub output_audio_tokens: u32,
}
