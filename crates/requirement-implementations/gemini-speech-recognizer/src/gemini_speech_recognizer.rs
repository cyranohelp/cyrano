use std::sync::Arc;

use cyrano_ai_support_session::{SpeechRecognizer, Transcription};
use cyrano_transcription_stream::start_transcription_stream;

use crate::run_transcription_stream::{SAMPLE_RATE, run_transcription_stream};

/// Recognizes speech while the user speaks, in whichever of the desktop app's
/// languages they speak: it streams the microphone straight to Gemini's Live
/// API, in a Live API session that it opens with the user's provider key.
pub struct GeminiSpeechRecognizer {
    provider_key: Arc<str>,
    transcription_model: Arc<str>,
}

impl GeminiSpeechRecognizer {
    /// A speech recognizer whose streams `transcription_model` transcribes,
    /// by the name that Gemini gives it, without the `models/` prefix.
    pub fn new(provider_key: String, transcription_model: String) -> Self {
        GeminiSpeechRecognizer {
            provider_key: Arc::from(provider_key),
            transcription_model: Arc::from(transcription_model),
        }
    }
}

impl SpeechRecognizer for GeminiSpeechRecognizer {
    fn start_transcription(&self) -> Box<dyn Transcription> {
        let provider_key = Arc::clone(&self.provider_key);
        let transcription_model = Arc::clone(&self.transcription_model);
        start_transcription_stream(SAMPLE_RATE, move |transcription_channel| {
            run_transcription_stream(&provider_key, &transcription_model, transcription_channel)
        })
    }
}
