use std::time::Duration;

use crate::logic::AiSupportSessionRecord;
use crate::{Helper, Language, PixelRect, Requirements, SoundEffect, Voice};

/// Everything the AI support session's activities share.
pub(crate) struct Context {
    pub(crate) requirements: Requirements,
    /// The desktop app's own language, which the AI support session speaks until the guidance
    /// model writes in another.
    pub(crate) language: Language,
    pub(crate) additional_instructions: String,
    /// Whether the sound effects play, as the configuration says.
    pub(crate) sound_effects: bool,
    pub(crate) record: AiSupportSessionRecord,
    /// Where the user interface last said the panel is.
    pub(crate) panel_area: Option<PixelRect>,
    /// The helper whose helper call came while the panel was busy, or rang
    /// unanswered in place of a step or an indication, the last of them:
    /// their missed call shows once the panel is free, unless they call
    /// again first.
    pub(crate) missed_call_helper: Option<Helper>,
    /// Until when the panel offers the waiting update no more, a day after
    /// the user left it for later.
    pub(crate) update_offer_hidden_until: Option<Duration>,
}

impl Context {
    /// Drops the pending missed call of the helper of `helper_id`, whose new
    /// helper call is about to ring.
    pub(crate) fn forget_missed_call_of(&mut self, helper_id: &str) {
        if self.missed_call_helper.as_ref().is_some_and(|missed_call_helper| missed_call_helper.id == helper_id) {
            self.missed_call_helper = None;
        }
    }

    pub(crate) fn now(&self) -> Duration {
        self.requirements.clock.now()
    }

    /// What the AI support session speaks now, and is guided in: the language the
    /// guidance model last wrote in, which is the request's when it is one of
    /// the desktop app's, and the desktop app's own before the model first answers.
    pub(crate) fn spoken_language(&self) -> Language {
        self.record.guidance_language.unwrap_or(self.language)
    }

    /// Says `text`, unless the voice is off.
    pub(crate) fn speak(&self, text: &str) {
        if let Some(speech_synthesizer) = &self.requirements.speech_synthesizer {
            speech_synthesizer.speak(text, self.spoken_language());
        }
    }

    pub(crate) fn stop_speaking(&self) {
        if let Some(speech_synthesizer) = &self.requirements.speech_synthesizer {
            speech_synthesizer.stop();
        }
    }

    /// Starts playing `sound_effect`, unless the sound effects are off: how
    /// long it plays from now, or `None` when it does not play.
    pub(crate) fn play_sound_effect(&self, sound_effect: SoundEffect) -> Option<Duration> {
        let plays = match sound_effect {
            // A helper call that the user does not hear is one that they
            // cannot answer: the ringtone is no decoration, and plays with
            // the sound effects off.
            SoundEffect::Ringtone => true,
            SoundEffect::Knocks | SoundEffect::BellRising | SoundEffect::BellFalling => self.sound_effects,
        };
        if !plays {
            return None;
        }
        self.requirements.sound_effect_player.play(sound_effect)
    }

    pub(crate) fn voice(&self) -> Voice {
        match &self.requirements.speech_synthesizer {
            None => Voice::Off,
            Some(speech_synthesizer) if speech_synthesizer.is_speaking() => Voice::Speaking,
            Some(_) => Voice::Silent,
        }
    }
}
