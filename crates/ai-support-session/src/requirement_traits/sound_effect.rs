/// A short sound that the desktop app plays for the user to hear.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundEffect {
    /// Three quick wooden knocks, as the AI support session starts
    /// listening: the microphone opens once they have played, so that it
    /// does not record them.
    Knocks,
    /// A bell's two notes, rising, as a remote support session connects: the
    /// helper now sees the screen and hears the microphone.
    BellRising,
    /// The same two notes, falling, as a remote support session that had
    /// connected ends.
    BellFalling,
    /// A ringtone, repeated for up to a minute while a helper call rings. It
    /// plays even with the sound effects off: the user must hear the helper
    /// call to answer it.
    Ringtone,
}
