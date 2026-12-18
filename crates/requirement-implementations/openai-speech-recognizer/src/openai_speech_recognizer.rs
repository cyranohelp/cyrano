use std::sync::Arc;

use cyrano_ai_support_session::{SpeechRecognizer, Transcription};
use cyrano_cloud_client::TranscriptionStream;
use cyrano_transcription_stream::start_transcription_stream;

use crate::TranscriptionEndpoint;
use crate::run_transcription_stream::run_transcription_stream;

/// Recognizes speech while the user speaks, in whichever of the desktop app's
/// languages they speak: it streams the microphone straight to OpenAI's
/// Realtime API, in a Realtime session that it opens with the user's
/// provider key or with a secret that Cyrano's server issues. The audio
/// never passes through Cyrano's server.
pub struct OpenAiSpeechRecognizer {
    transcription_endpoint: Arc<TranscriptionEndpoint>,
}

impl OpenAiSpeechRecognizer {
    pub fn new(transcription_endpoint: TranscriptionEndpoint) -> Self {
        OpenAiSpeechRecognizer { transcription_endpoint: Arc::new(transcription_endpoint) }
    }
}

impl SpeechRecognizer for OpenAiSpeechRecognizer {
    fn start_transcription(&self) -> Box<dyn Transcription> {
        let transcription_endpoint = Arc::clone(&self.transcription_endpoint);
        start_transcription_stream(TranscriptionStream::SAMPLE_RATE, move |transcription_channel| {
            run_transcription_stream(&transcription_endpoint, transcription_channel)
        })
    }
}
