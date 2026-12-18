/// A recording made only to show the microphone's loudness. Dropping it stops
/// the recording.
pub trait MicrophoneTest: Send {
    /// The current loudness, from 0 (silence) to 1 (full scale).
    fn level(&mut self) -> f32;
}
