use cyrano_ai_support_session::{Language, SpeechSynthesizer};
use cyrano_speech_stream::SpeechStreamReader;

use crate::run_speech_stream::{SAMPLE_RATE, run_speech_stream};

/// Reads each text aloud in its language, with Gemini's voice: it sends the
/// text straight to Gemini's Live API, in a Live API session that it opens
/// with the user's provider key, and plays the audio as it comes back.
pub struct GeminiSpeechSynthesizer {
    speech_stream_reader: SpeechStreamReader,
}

impl GeminiSpeechSynthesizer {
    /// A speech synthesizer that reads with `speech_model`, by Gemini's name
    /// of it without the `models/` prefix, in `voice`, by Gemini's name of
    /// it.
    pub fn new(provider_key: String, speech_model: String, voice: String) -> Self {
        let speech_stream_reader = SpeechStreamReader::new(SAMPLE_RATE, move |text, language, stopped| {
            run_speech_stream(&provider_key, &speech_model, &voice, text, language, stopped)
        });
        GeminiSpeechSynthesizer { speech_stream_reader }
    }
}

impl SpeechSynthesizer for GeminiSpeechSynthesizer {
    fn speak(&self, text: &str, language: Language) {
        self.speech_stream_reader.speak(text, language);
    }

    fn stop(&self) {
        self.speech_stream_reader.stop();
    }

    fn is_speaking(&self) -> bool {
        self.speech_stream_reader.is_speaking()
    }
}
