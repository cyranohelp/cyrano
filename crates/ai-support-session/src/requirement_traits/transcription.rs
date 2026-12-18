use crate::{Pending, RecordedAudio, Request, RequirementError};

/// Speech being recognized while the user speaks. Dropping it abandons it.
///
/// Its text is an untrusted boundary. The transcript only shows what is being
/// heard; the final transcript is what the AI support session acts on, which the
/// implementation parses with [`Request::parse`].
pub trait Transcription: Send {
    /// Takes the audio recorded after the audio it was sent before. It
    /// returns at once.
    fn send_audio(&mut self, recorded_audio: RecordedAudio);

    /// The transcript so far: everything heard, the latest guesses included,
    /// which later audio may still revise. Fails once the transcription has
    /// failed.
    fn transcript(&mut self) -> Result<String, RequirementError>;

    /// Ends the audio, and gives the final transcript as a request, or `None`
    /// when nothing was said.
    fn finish(self: Box<Self>) -> Pending<Result<Option<Request>, RequirementError>>;
}
