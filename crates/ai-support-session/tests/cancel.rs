mod common;

use std::time::Duration;

use common::{Mocks, advance_for, advance_until};
use cyrano_ai_support_session::{
    ClickStep, Command, Guidance, Language, ManualStep, Phase, PixelRect, Screenshot, Step,
};

#[test]
fn cancel_while_listening_returns_to_idle() {
    // Setup SUT
    let mocks = Mocks::new();
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::Cancel);

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Idle);
}

#[test]
fn cancel_on_a_click_step_returns_to_idle() {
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
        instruction: "Clicca su «Scansiona»".to_string(),
        detail: None,
        target: PixelRect { x: 100.0, y: 100.0, width: 50.0, height: 20.0 },
        recovery: false,
        completes_request: false,
        caution_level: None,
    })));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    // Exercise
    ai_support_session.handle(Command::Cancel);

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Idle);
}

#[test]
fn cancel_on_a_click_step_drops_the_guidance_conversation() {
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
        instruction: "Clicca su «Scansiona»".to_string(),
        detail: None,
        target: PixelRect { x: 100.0, y: 100.0, width: 50.0, height: 20.0 },
        recovery: false,
        completes_request: false,
        caution_level: None,
    })));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    // Exercise
    ai_support_session.handle(Command::Cancel);

    // Verify
    assert_eq!(mocks.guidance_model.conversations_dropped(), 1);
}

#[test]
fn cancel_while_checking_returns_to_idle_and_asks_nothing_more() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Manual(ManualStep {
        instruction: "Metti il foglio nello scanner, a faccia in giù.".to_string(),
        detail: None,
        recovery: false,
        completes_request: false,
        caution_level: None,
    })));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ManualStep { .. }));
    ai_support_session.handle(Command::Next);

    // Exercise
    ai_support_session.handle(Command::Cancel);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(5));

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Idle);
    assert_eq!(mocks.guidance_model.guidance_queries().len(), 1);
}

#[test]
fn cancel_stops_the_desktop_apps_voice() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Manual(ManualStep {
        instruction: "Metti il foglio nello scanner, a faccia in giù.".to_string(),
        detail: None,
        recovery: false,
        completes_request: false,
        caution_level: None,
    })));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ManualStep { .. }));
    let stops_before_cancelling = mocks.speech_synthesizer.stops();

    // Exercise
    ai_support_session.handle(Command::Cancel);

    // Verify
    assert_eq!(mocks.speech_synthesizer.stops(), stops_before_cancelling + 1);
}

#[test]
fn a_new_ai_support_session_after_cancel_starts_from_step_one() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.speech_recognizer.push_text("Voglio stampare");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    for _ in 0..3 {
        mocks.guidance_model.push_guidance(Guidance::Step(Step::Manual(ManualStep {
            instruction: "Premi Avanti.".to_string(),
            detail: None,
            recovery: false,
            completes_request: false,
            caution_level: None,
        })));
    }

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ManualStep { .. }));
    ai_support_session.handle(Command::Next);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ManualStep { number: 2, .. }));
    ai_support_session.handle(Command::Cancel);

    // Exercise
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ManualStep { .. }));

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::ManualStep { number: 1, .. }));
}

#[test]
fn asking_for_help_at_a_click_step_listens_for_a_new_request() {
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
        instruction: "Clicca su «Scansiona»".to_string(),
        detail: None,
        target: PixelRect { x: 100.0, y: 100.0, width: 50.0, height: 20.0 },
        recovery: false,
        completes_request: false,
        caution_level: None,
    })));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    // Exercise
    ai_support_session.handle(Command::StartAiSupportSession);

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::Listening { .. }));
}

#[test]
fn a_request_made_after_asking_again_at_a_step_goes_to_a_new_conversation() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.speech_recognizer.push_text("Voglio stampare un documento");
    for _ in 0..2 {
        mocks.screen_capturer.push_screenshot(Screenshot {
            width: 4,
            height: 4,
            rgba: vec![0; 64].into(),
            scale_factor: 1.0,
        });
    }
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Click(ClickStep {
        instruction: "Clicca su «Scansiona»".to_string(),
        detail: None,
        target: PixelRect { x: 100.0, y: 100.0, width: 50.0, height: 20.0 },
        recovery: false,
        completes_request: false,
        caution_level: None,
    })));
    mocks.guidance_model.push_guidance(Guidance::CannotHelp);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    // Exercise
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::CannotHelp));

    // Verify
    assert_eq!(mocks.guidance_model.conversations().len(), 2);
}

#[test]
fn asking_for_help_after_the_desktop_app_cannot_help_listens_again() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::CannotHelp);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::CannotHelp));

    // Exercise
    ai_support_session.handle(Command::StartAiSupportSession);

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::Listening { .. }));
}

#[test]
fn asking_again_while_the_desktop_app_shows_takes_no_screenshot_where_it_would_show() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.screen_capturer.set_shows_desktop_app(true);
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::CannotHelp);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::CannotHelp));
    let captures_before = mocks.screen_capturer.captures_taken();

    // Exercise
    ai_support_session.handle(Command::StartAiSupportSession);

    // Verify
    assert_eq!(mocks.screen_capturer.captures_taken(), captures_before);
}
