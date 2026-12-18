mod common;

use std::time::Duration;

use common::{Mocks, advance_for};
use cyrano_ai_support_session::{ClickStep, Command, Guidance, Language, PixelRect, Screenshot, Step, Voice};

#[test]
fn while_a_step_is_read_aloud_the_voice_is_speaking() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Click(ClickStep {
        instruction: "Fai doppio clic qui".to_string(),
        detail: None,
        target: PixelRect { x: 28.0, y: 484.0, width: 200.0, height: 184.0 },
        recovery: false,
        completes_request: false,
        caution_level: None,
    })));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(300));

    // Verify
    assert_eq!(ai_support_session.state().voice, Voice::Speaking);
}

#[test]
fn once_the_step_has_been_read_the_voice_is_silent() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Click(ClickStep {
        instruction: "Fai doppio clic qui".to_string(),
        detail: None,
        target: PixelRect { x: 28.0, y: 484.0, width: 200.0, height: 184.0 },
        recovery: false,
        completes_request: false,
        caution_level: None,
    })));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(300));

    // Exercise
    mocks.speech_synthesizer.finish_speaking();

    // Verify
    assert_eq!(ai_support_session.state().voice, Voice::Silent);
}

#[test]
fn without_a_speech_synthesizer_the_voice_is_off_during_a_step() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Click(ClickStep {
        instruction: "Fai doppio clic qui".to_string(),
        detail: None,
        target: PixelRect { x: 28.0, y: 484.0, width: 200.0, height: 184.0 },
        recovery: false,
        completes_request: false,
        caution_level: None,
    })));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session_without_voice(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(300));

    // Verify
    assert_eq!(ai_support_session.state().voice, Voice::Off);
}
