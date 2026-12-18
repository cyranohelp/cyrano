use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use cyrano_ai_support_session::{SoundEffect, SoundEffectPlayer};

use crate::play_on_default_output::play_on_default_output;
use crate::wav_samples::{SAMPLE_RATE, wav_samples};

const KNOCKS_WAV: &[u8] = include_bytes!("../../../../assets/sounds/knocks.wav");
const BELL_RISING_WAV: &[u8] = include_bytes!("../../../../assets/sounds/bell-rising.wav");
const BELL_FALLING_WAV: &[u8] = include_bytes!("../../../../assets/sounds/bell-falling.wav");
const RINGTONE_WAV: &[u8] = include_bytes!("../../../../assets/sounds/ringtone.wav");

/// How much later than `play` returns a sound effect ends, beyond its own
/// duration: the output's opening and buffering. The microphone opens after
/// the knocks and this, so that it does not record their end.
const OUTPUT_LATENCY: Duration = Duration::from_millis(100);

/// Plays the sound effects on the system's default output device, each on a
/// thread of its own, which opens the output for it and closes it after.
pub struct CpalSoundEffectPlayer {
    knocks: Arc<[f32]>,
    bell_rising: Arc<[f32]>,
    bell_falling: Arc<[f32]>,
    ringtone: Arc<[f32]>,
    output: Arc<OutputAvailability>,
}

/// Whether the output opened at its last try, which each sound effect makes
/// again: where it did not, as in a container without audio, the AI support
/// session does not wait for the knocks.
#[derive(Default)]
struct OutputAvailability {
    failed: AtomicBool,
    /// Whether a failure has been logged: only the first is.
    failure_logged: AtomicBool,
}

impl CpalSoundEffectPlayer {
    /// Tries the output at once, playing nothing, so that where there is
    /// none the first knocks already do not delay listening.
    pub fn new() -> Self {
        let cpal_sound_effect_player = CpalSoundEffectPlayer {
            knocks: wav_samples(KNOCKS_WAV).into(),
            bell_rising: wav_samples(BELL_RISING_WAV).into(),
            bell_falling: wav_samples(BELL_FALLING_WAV).into(),
            ringtone: wav_samples(RINGTONE_WAV).into(),
            output: Arc::default(),
        };
        cpal_sound_effect_player.play_in_background(Arc::from([]));
        cpal_sound_effect_player
    }

    fn play_in_background(&self, samples: Arc<[f32]>) {
        let output = Arc::clone(&self.output);
        let spawned = thread::Builder::new()
            .name("sound-effect".to_string())
            .spawn(move || output.record(play_on_default_output(samples)));
        if let Err(error) = spawned {
            self.output.record(Err(error.to_string()));
        }
    }
}

impl Default for CpalSoundEffectPlayer {
    fn default() -> Self {
        Self::new()
    }
}

impl SoundEffectPlayer for CpalSoundEffectPlayer {
    fn play(&self, sound_effect: SoundEffect) -> Option<Duration> {
        let samples = match sound_effect {
            SoundEffect::Knocks => &self.knocks,
            SoundEffect::BellRising => &self.bell_rising,
            SoundEffect::BellFalling => &self.bell_falling,
            SoundEffect::Ringtone => &self.ringtone,
        };
        let duration = Duration::from_secs_f64(samples.len() as f64 / f64::from(SAMPLE_RATE));
        // Read before this try, which ends later.
        let output_failed = self.output.failed.load(Ordering::Relaxed);
        self.play_in_background(Arc::clone(samples));
        (!output_failed).then_some(duration + OUTPUT_LATENCY)
    }
}

impl OutputAvailability {
    /// Records how the output's last try went, and logs its first failure.
    fn record(&self, result: Result<(), String>) {
        self.failed.store(result.is_err(), Ordering::Relaxed);
        if let Err(problem) = result
            && !self.failure_logged.swap(true, Ordering::Relaxed)
        {
            eprintln!("cyrano: the sound effects cannot play: {problem} (later failures are not logged)");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The fields of `wav`'s canonical header that `wav_samples` assumes:
    /// its format, channels, sample rate and bits per sample, and that the
    /// samples follow it to the end of the file.
    fn header_fields(wav: &[u8]) -> (u16, u16, u32, u16, bool) {
        let u16_at = |index: usize| u16::from_le_bytes([wav[index], wav[index + 1]]);
        let u32_at = |index: usize| u32::from_le_bytes([wav[index], wav[index + 1], wav[index + 2], wav[index + 3]]);
        let data_to_the_end = &wav[36..40] == b"data" && u32_at(40) as usize == wav.len() - 44;
        (u16_at(20), u16_at(22), u32_at(24), u16_at(34), data_to_the_end)
    }

    #[test]
    fn every_sound_effect_is_mono_16_bit_pcm_at_48_khz_after_a_canonical_header() {
        // Exercise
        let headers_fields = [KNOCKS_WAV, BELL_RISING_WAV, BELL_FALLING_WAV, RINGTONE_WAV].map(header_fields);

        // Verify
        assert_eq!(headers_fields, [(1, 1, SAMPLE_RATE, 16, true); 4]);
    }
}
