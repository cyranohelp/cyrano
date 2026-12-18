use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use cyrano_ai_support_session::{RequirementError, SpeechRecognizer, Transcription};

use crate::scripted_transcription::ScriptedTranscription;
use crate::transcription_script::TranscriptionScript;

/// Plays the scripted transcriptions in order, whatever was recorded. Without
/// one left, a transcription fails when it finishes.
#[derive(Clone, Default)]
pub struct ScriptedSpeechRecognizer {
    shared: Arc<Mutex<Shared>>,
    delay: Duration,
}

#[derive(Default)]
pub(crate) struct Shared {
    transcription_scripts: VecDeque<TranscriptionScript>,
    pub(crate) samples_sent: usize,
}

impl ScriptedSpeechRecognizer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Gives the final transcript only after `delay`, like a real service.
    pub fn with_delay(delay: Duration) -> Self {
        ScriptedSpeechRecognizer { delay, ..Self::default() }
    }

    /// A transcription that hears nothing until it finishes, with `text` as
    /// its final transcript.
    pub fn push_text(&self, text: &str) {
        self.push_transcripts(&[], text);
    }

    /// A transcription that gives `transcripts` in turn, one each time the
    /// AI support session asks, then keeps the last; it finishes with
    /// `final_transcript`.
    pub fn push_transcripts(&self, transcripts: &[&str], final_transcript: &str) {
        self.push(TranscriptionScript::new(transcripts, None, Ok(final_transcript.to_string())));
    }

    /// A transcription that fails with `requirement_error` when it finishes.
    pub fn push_failure(&self, requirement_error: RequirementError) {
        self.push(TranscriptionScript::new(&[], None, Err(requirement_error)));
    }

    /// A transcription that gives `transcripts` in turn, then fails with
    /// `requirement_error` while the user still speaks.
    pub fn push_failure_while_listening(&self, transcripts: &[&str], requirement_error: RequirementError) {
        self.push(TranscriptionScript::new(transcripts, Some(requirement_error.clone()), Err(requirement_error)));
    }

    /// How many samples every transcription so far was sent.
    pub fn samples_sent(&self) -> usize {
        self.lock_shared().samples_sent
    }

    fn push(&self, transcription_script: TranscriptionScript) {
        self.lock_shared().transcription_scripts.push_back(transcription_script);
    }

    fn lock_shared(&self) -> MutexGuard<'_, Shared> {
        self.shared.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl SpeechRecognizer for ScriptedSpeechRecognizer {
    fn start_transcription(&self) -> Box<dyn Transcription> {
        let transcription_script = self.lock_shared().transcription_scripts.pop_front().unwrap_or_else(|| {
            TranscriptionScript::new(
                &[],
                None,
                Err(RequirementError::new("the scripted speech recognizer has no more transcriptions")),
            )
        });
        Box::new(ScriptedTranscription::new(transcription_script, Arc::clone(&self.shared), self.delay))
    }
}
