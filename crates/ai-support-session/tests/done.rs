mod common;

use std::time::Duration;

use common::{Mocks, advance_for, advance_until};
use cyrano_ai_support_session::{Command, Guidance, Language, Phase, Screenshot};

#[test]
fn done_shows_the_message_of_the_guidance_model() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks
        .guidance_model
        .push_guidance(Guidance::Done { message: Some("La scansione è pronta.".to_string()), announce: true });

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(300));

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Done { message: Some("La scansione è pronta.".to_string()) });
}

#[test]
fn done_is_spoken() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks
        .guidance_model
        .push_guidance(Guidance::Done { message: Some("La scansione è pronta.".to_string()), announce: true });

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(300));

    // Verify
    assert_eq!(mocks.speech_synthesizer.spoken_texts(), vec!["Fatto! La scansione è pronta.".to_string()]);
}

#[test]
fn done_stays_shown_for_two_seconds() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Done { message: None, announce: true });

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Done { .. }));

    // Exercise
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(1900));

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Done { message: None });
}

#[test]
fn done_closes_by_itself_after_two_seconds() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Done { message: None, announce: true });

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Done { .. }));

    // Exercise
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(2));

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Idle);
}

#[test]
fn close_closes_done_at_once() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Done { message: None, announce: true });

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Done { .. }));

    // Exercise
    ai_support_session.handle(Command::Close);

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Idle);
}

#[test]
fn done_closing_by_itself_lets_the_voice_finish() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Done { message: None, announce: true });

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Done { .. }));
    let stops_before_closing = mocks.speech_synthesizer.stops();

    // Exercise
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(2));

    // Verify
    assert_eq!(mocks.speech_synthesizer.stops(), stops_before_closing);
}

#[test]
fn done_that_is_not_to_be_announced_ends_the_ai_support_session_silently() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Done { message: None, announce: false });

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(300));

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Idle);
    assert_eq!(mocks.speech_synthesizer.spoken_texts(), Vec::<String>::new());
}
