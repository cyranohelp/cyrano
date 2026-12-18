use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use cyrano_ai_support_session::{Pending, RecordedAudio, Request, RequirementError, Transcription};

use crate::scripted_speech_recognizer::Shared;
use crate::transcription_script::TranscriptionScript;

/// A transcription that plays its script, and counts the samples it is sent.
pub(crate) struct ScriptedTranscription {
    script: TranscriptionScript,
    latest_transcript: String,
    shared: Arc<Mutex<Shared>>,
    delay: Duration,
}

impl ScriptedTranscription {
    pub(crate) fn new(script: TranscriptionScript, shared: Arc<Mutex<Shared>>, delay: Duration) -> Self {
        ScriptedTranscription { script, latest_transcript: String::new(), shared, delay }
    }
}

impl Transcription for ScriptedTranscription {
    fn send_audio(&mut self, recorded_audio: RecordedAudio) {
        self.shared.lock().unwrap_or_else(PoisonError::into_inner).samples_sent += recorded_audio.samples.len();
    }

    fn transcript(&mut self) -> Result<String, RequirementError> {
        match self.script.transcripts.pop_front() {
            Some(transcript) => self.latest_transcript = transcript,
            None => {
                if let Some(failure) = &self.script.failure_while_listening {
                    return Err(failure.clone());
                }
            }
        }
        Ok(self.latest_transcript.clone())
    }

    fn finish(self: Box<Self>) -> Pending<Result<Option<Request>, RequirementError>> {
        let answer = self.script.final_transcript.map(|text| Request::parse(&text));
        if self.delay.is_zero() {
            Pending::ready(answer)
        } else {
            let delay = self.delay;
            Pending::spawn(move || {
                thread::sleep(delay);
                answer
            })
        }
    }
}
