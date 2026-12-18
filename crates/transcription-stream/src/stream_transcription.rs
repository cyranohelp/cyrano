use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;

use cyrano_ai_support_session::{Pending, RecordedAudio, Request, RequirementError, Transcription};

use crate::stream_input::StreamInput;

/// What a transcription stream has published for the AI support session: everything
/// heard so far, and the failure that ended the stream, if one did.
#[derive(Debug, Default)]
pub(crate) struct PublishedTranscript {
    pub(crate) transcript: String,
    pub(crate) failure: Option<RequirementError>,
}

/// A transcription whose stream runs on a thread of its own. Dropping it
/// abandons the stream.
pub(crate) struct StreamTranscription {
    stream_input_sender: Sender<StreamInput>,
    published_transcript: Arc<Mutex<PublishedTranscript>>,
    stream_thread: JoinHandle<Result<Option<Request>, RequirementError>>,
}

impl StreamTranscription {
    pub(crate) fn new(
        stream_input_sender: Sender<StreamInput>,
        published_transcript: Arc<Mutex<PublishedTranscript>>,
        stream_thread: JoinHandle<Result<Option<Request>, RequirementError>>,
    ) -> StreamTranscription {
        StreamTranscription { stream_input_sender, published_transcript, stream_thread }
    }
}

impl Transcription for StreamTranscription {
    fn send_audio(&mut self, recorded_audio: RecordedAudio) {
        // A stream that has ended takes no more: its failure shows in the
        // transcript.
        let _ = self.stream_input_sender.send(StreamInput::Audio(recorded_audio));
    }

    fn transcript(&mut self) -> Result<String, RequirementError> {
        let published_transcript = self.published_transcript.lock().unwrap_or_else(PoisonError::into_inner);
        match &published_transcript.failure {
            Some(failure) => Err(failure.clone()),
            None => Ok(published_transcript.transcript.clone()),
        }
    }

    fn finish(self: Box<Self>) -> Pending<Result<Option<Request>, RequirementError>> {
        let StreamTranscription { stream_input_sender, stream_thread, .. } = *self;
        // The stream may have ended already: its thread then has the outcome.
        let _ = stream_input_sender.send(StreamInput::End);
        Pending::spawn(move || {
            stream_thread
                .join()
                .unwrap_or_else(|_| Err(RequirementError::new("the speech recognizer's stream stopped unexpectedly")))
        })
    }
}
