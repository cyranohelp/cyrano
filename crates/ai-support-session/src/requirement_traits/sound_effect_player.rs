use std::time::Duration;

use crate::SoundEffect;

/// Plays the desktop app's sound effects.
pub trait SoundEffectPlayer: Send {
    /// Starts playing `sound_effect` and returns at once: how long it plays
    /// from now, or `None` when it cannot play, as where there is no audio
    /// output.
    fn play(&self, sound_effect: SoundEffect) -> Option<Duration>;
}
