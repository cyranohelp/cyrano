use std::time::Duration;

use cyrano_ai_support_session::Language;

/// What one model made of one clip, in one repetition.
pub(crate) struct ClipResult {
    pub(crate) model: String,
    pub(crate) clip_name: String,
    pub(crate) language: Language,
    pub(crate) repetition: usize,
    /// The final transcript, or why the stream failed.
    pub(crate) transcript: Result<String, String>,
    /// From the end of the audio to the final transcript.
    pub(crate) latency: Duration,
    /// The seconds of audio streamed, silences included, which the AI
    /// providers charge.
    pub(crate) streamed_seconds: f64,
}
