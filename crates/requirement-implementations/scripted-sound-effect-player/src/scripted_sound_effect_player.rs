use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use cyrano_ai_support_session::{SoundEffect, SoundEffectPlayer};

/// Records the sound effects that it is asked to play instead of playing
/// them. Each lasts no time, unless [`ScriptedSoundEffectPlayer::set_duration`]
/// says otherwise.
#[derive(Clone)]
pub struct ScriptedSoundEffectPlayer {
    record: Arc<Mutex<SoundEffectRecord>>,
}

struct SoundEffectRecord {
    played_sound_effects: Vec<SoundEffect>,
    /// How long each sound effect plays, or `None` when none can play.
    duration: Option<Duration>,
}

impl ScriptedSoundEffectPlayer {
    pub fn new() -> Self {
        ScriptedSoundEffectPlayer {
            record: Arc::new(Mutex::new(SoundEffectRecord {
                played_sound_effects: Vec::new(),
                duration: Some(Duration::ZERO),
            })),
        }
    }

    /// How long every sound effect played from now on lasts, or `None` for
    /// a player that cannot play any, as without an audio output.
    pub fn set_duration(&self, duration: Option<Duration>) {
        self.lock_record().duration = duration;
    }

    /// The sound effects that it was asked to play, in order, those that
    /// could not play included.
    pub fn played_sound_effects(&self) -> Vec<SoundEffect> {
        self.lock_record().played_sound_effects.clone()
    }

    fn lock_record(&self) -> MutexGuard<'_, SoundEffectRecord> {
        self.record.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Default for ScriptedSoundEffectPlayer {
    fn default() -> Self {
        Self::new()
    }
}

impl SoundEffectPlayer for ScriptedSoundEffectPlayer {
    fn play(&self, sound_effect: SoundEffect) -> Option<Duration> {
        let mut record = self.lock_record();
        record.played_sound_effects.push(sound_effect);
        record.duration
    }
}
