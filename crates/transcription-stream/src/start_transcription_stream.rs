use std::sync::mpsc;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use cyrano_ai_support_session::{Request, RequirementError, Transcription};

use crate::TranscriptionChannel;
use crate::stream_transcription::{PublishedTranscript, StreamTranscription};

/// Starts a transcription whose stream runs on a thread of its own:
/// `run_transcription_stream` speaks the AI provider's protocol, with the
/// recording at `sample_rate`, and returns the final transcript, empty when
/// the stream was abandoned or carried too little audio. The final
/// transcript becomes the request; a failure is
/// published to the AI support session.
pub fn start_transcription_stream(
    sample_rate: u32,
    run_transcription_stream: impl FnOnce(&mut TranscriptionChannel) -> Result<String, RequirementError> + Send + 'static,
) -> Box<dyn Transcription> {
    let (stream_input_sender, stream_inputs) = mpsc::channel();
    let published_transcript = Arc::new(Mutex::new(PublishedTranscript::default()));
    let mut transcription_channel =
        TranscriptionChannel::new(sample_rate, stream_inputs, Arc::clone(&published_transcript));
    let stream_published_transcript = Arc::clone(&published_transcript);
    let stream_thread = thread::spawn(move || match run_transcription_stream(&mut transcription_channel) {
        Ok(final_transcript) => Ok(Request::parse(&final_transcript)),
        Err(requirement_error) => {
            stream_published_transcript.lock().unwrap_or_else(PoisonError::into_inner).failure =
                Some(requirement_error.clone());
            Err(requirement_error)
        }
    });
    Box::new(StreamTranscription::new(stream_input_sender, published_transcript, stream_thread))
}
