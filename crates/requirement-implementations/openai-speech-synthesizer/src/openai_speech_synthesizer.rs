use cyrano_ai_support_session::{Language, SpeechSynthesizer};
use cyrano_cloud_client::SpeechStream;
use cyrano_speech_stream::SpeechStreamReader;

use crate::SpeechEndpoint;
use crate::run_speech_stream::run_speech_stream;

/// Reads each text aloud in its language, with OpenAI's voice: it sends the
/// text straight to OpenAI's Realtime API, in a Realtime session that it
/// opens with the user's provider key or with a secret that Cyrano's server
/// issues, and plays the audio as it comes back.
pub struct OpenAiSpeechSynthesizer {
    speech_stream_reader: SpeechStreamReader,
}

impl OpenAiSpeechSynthesizer {
    pub fn new(speech_endpoint: SpeechEndpoint) -> Self {
        let speech_stream_reader =
            SpeechStreamReader::new(SpeechStream::SAMPLE_RATE, move |text, language, stopped| {
                run_speech_stream(&speech_endpoint, text, language, stopped)
            });
        OpenAiSpeechSynthesizer { speech_stream_reader }
    }
}

impl SpeechSynthesizer for OpenAiSpeechSynthesizer {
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
