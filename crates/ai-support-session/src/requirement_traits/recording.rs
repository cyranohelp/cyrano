use crate::RecordedAudio;

/// A recording in progress. Dropping it stops it and discards the audio not
/// yet taken.
pub trait Recording: Send {
    /// The current loudness, from 0 (silence) to 1 (full scale): the root mean
    /// square of the most recent tenth of a second.
    fn level(&mut self) -> f32;

    /// The audio recorded since it was last taken, which the recording then
    /// no longer keeps.
    fn take_audio(&mut self) -> RecordedAudio;

    /// Stops recording, and gives the audio not yet taken.
    fn finish(self: Box<Self>) -> RecordedAudio;
}
