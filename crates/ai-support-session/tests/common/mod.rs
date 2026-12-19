//! Generic utilities for the AI support session tests. They supply no test data.

#![allow(dead_code, reason = "each test file uses only some of the utilities")]

use std::time::Duration;

use cyrano_ai_support_session::{AiSupportSession, Language, Phase, PixelPoint, PointerSnapshot, Requirements};
use cyrano_scripted_clock::ScriptedClock;
use cyrano_scripted_guidance_model::ScriptedGuidanceModel;
use cyrano_scripted_helper_call_receiver::ScriptedHelperCallReceiver;
use cyrano_scripted_key_observer::ScriptedKeyObserver;
use cyrano_scripted_microphone::ScriptedMicrophone;
use cyrano_scripted_pointer_observer::ScriptedPointerObserver;
use cyrano_scripted_screen_capturer::ScriptedScreenCapturer;
use cyrano_scripted_sound_effect_player::ScriptedSoundEffectPlayer;
use cyrano_scripted_speech_recognizer::ScriptedSpeechRecognizer;
use cyrano_scripted_speech_synthesizer::ScriptedSpeechSynthesizer;
use cyrano_scripted_update_installer::ScriptedUpdateInstaller;

/// How far the clock moves between two advances of the AI support session.
const TICK: Duration = Duration::from_millis(10);
/// How long `advance_until` waits for a phase before failing the test.
const PATIENCE: Duration = Duration::from_secs(120);

/// Scripted implementations of every requirement, all without a script.
pub struct Mocks {
    pub guidance_model: ScriptedGuidanceModel,
    pub microphone: ScriptedMicrophone,
    pub speech_recognizer: ScriptedSpeechRecognizer,
    pub speech_synthesizer: ScriptedSpeechSynthesizer,
    pub sound_effect_player: ScriptedSoundEffectPlayer,
    pub screen_capturer: ScriptedScreenCapturer,
    pub pointer_observer: ScriptedPointerObserver,
    pub key_observer: ScriptedKeyObserver,
    pub clock: ScriptedClock,
    pub helper_call_receiver: ScriptedHelperCallReceiver,
    pub update_installer: ScriptedUpdateInstaller,
}

impl Mocks {
    pub fn new() -> Mocks {
        Mocks {
            guidance_model: ScriptedGuidanceModel::new(),
            microphone: ScriptedMicrophone::new(),
            speech_recognizer: ScriptedSpeechRecognizer::new(),
            speech_synthesizer: ScriptedSpeechSynthesizer::new(),
            sound_effect_player: ScriptedSoundEffectPlayer::new(),
            screen_capturer: ScriptedScreenCapturer::new(),
            pointer_observer: ScriptedPointerObserver::new(),
            key_observer: ScriptedKeyObserver::new(),
            clock: ScriptedClock::new(),
            helper_call_receiver: ScriptedHelperCallReceiver::new(),
            update_installer: ScriptedUpdateInstaller::new(),
        }
    }

    pub fn ai_support_session(&self, language: Language, additional_instructions: &str) -> AiSupportSession {
        self.ai_support_session_with(language, additional_instructions, true, true, true)
    }

    /// An AI support session with the voice off: it has no speech synthesizer.
    pub fn ai_support_session_without_voice(
        &self,
        language: Language,
        additional_instructions: &str,
    ) -> AiSupportSession {
        self.ai_support_session_with(language, additional_instructions, false, true, true)
    }

    /// An AI support session that cannot see the user's clicks: it has no
    /// pointer observer.
    pub fn ai_support_session_without_pointer_observer(
        &self,
        language: Language,
        additional_instructions: &str,
    ) -> AiSupportSession {
        self.ai_support_session_with(language, additional_instructions, true, false, true)
    }

    /// An AI support session with the sound effects off.
    pub fn ai_support_session_without_sound_effects(
        &self,
        language: Language,
        additional_instructions: &str,
    ) -> AiSupportSession {
        self.ai_support_session_with(language, additional_instructions, true, true, false)
    }

    fn ai_support_session_with(
        &self,
        language: Language,
        additional_instructions: &str,
        voice_on: bool,
        pointer_observed: bool,
        sound_effects_on: bool,
    ) -> AiSupportSession {
        let speech_synthesizer = voice_on.then(|| {
            Box::new(self.speech_synthesizer.clone()) as Box<dyn cyrano_ai_support_session::SpeechSynthesizer>
        });
        let pointer_observer = pointer_observed
            .then(|| Box::new(self.pointer_observer.clone()) as Box<dyn cyrano_ai_support_session::PointerObserver>);
        AiSupportSession::new(
            Requirements {
                guidance_model: Box::new(self.guidance_model.clone()),
                microphone: Box::new(self.microphone.clone()),
                speech_recognizer: Box::new(self.speech_recognizer.clone()),
                speech_synthesizer,
                sound_effect_player: Box::new(self.sound_effect_player.clone()),
                screen_capturer: Box::new(self.screen_capturer.clone()),
                pointer_observer,
                key_observer: Some(Box::new(self.key_observer.clone())),
                clock: Box::new(self.clock.clone()),
                helper_call_receiver: Box::new(self.helper_call_receiver.clone()),
                update_installer: Some(Box::new(self.update_installer.clone())),
            },
            language,
            additional_instructions.to_string(),
            sound_effects_on,
        )
    }
}

/// Moves the clock forward by `duration` in small ticks, advancing the
/// AI support session after each.
pub fn advance_for(ai_support_session: &mut AiSupportSession, clock: &ScriptedClock, duration: Duration) {
    let mut elapsed = Duration::ZERO;
    while elapsed < duration {
        clock.advance(TICK);
        ai_support_session.advance();
        elapsed += TICK;
    }
}

/// Advances the AI support session tick by tick until its phase satisfies `predicate`.
pub fn advance_until(
    ai_support_session: &mut AiSupportSession,
    clock: &ScriptedClock,
    predicate: impl Fn(&Phase) -> bool,
) {
    let mut elapsed = Duration::ZERO;
    while !predicate(&ai_support_session.state().phase) {
        assert!(elapsed < PATIENCE, "the AI support session stayed in {:?}", ai_support_session.state().phase);
        clock.advance(TICK);
        ai_support_session.advance();
        elapsed += TICK;
    }
}

/// Presses and releases the primary button at `position`, advancing the AI support
/// session after each change.
pub fn click_at(
    ai_support_session: &mut AiSupportSession,
    pointer_observer: &ScriptedPointerObserver,
    position: PixelPoint,
) {
    for primary_button_down in [false, true, false] {
        pointer_observer.set(PointerSnapshot {
            position,
            primary_button_down,
            other_button_down: false,
            press_counts: None,
        });
        ai_support_session.advance();
    }
}

/// Presses and releases the right button at `position`, advancing the AI support
/// session after each change.
pub fn right_click_at(
    ai_support_session: &mut AiSupportSession,
    pointer_observer: &ScriptedPointerObserver,
    position: PixelPoint,
) {
    for other_button_down in [false, true, false] {
        pointer_observer.set(PointerSnapshot {
            position,
            primary_button_down: false,
            other_button_down,
            press_counts: None,
        });
        ai_support_session.advance();
    }
}
