use crate::Transcription;

/// Turns speech into a request while the user speaks.
pub trait SpeechRecognizer: Send {
    /// Starts a transcription, which takes the audio as it is recorded. It
    /// returns at once: a failure to start shows in the transcription.
    fn start_transcription(&self) -> Box<dyn Transcription>;
}
