mod common;

use std::time::Duration;

use common::{Mocks, advance_for, advance_until};
use cyrano_ai_support_session::{
    Command, Guidance, Language, ManualStep, Phase, QueryReason, Screenshot, Step, StepOutcome, Voice,
};

#[test]
fn a_manual_step_shows_its_instruction_with_its_number() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    let manual_step = ManualStep {
        instruction: "Metti il foglio nello scanner, a faccia in giù.".to_string(),
        detail: None,
        recovery: false,
        completes_request: false,
        caution_level: None,
    };
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Manual(manual_step.clone())));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(300));

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::ManualStep { number: 1, step: manual_step });
}

#[test]
fn a_manual_step_speaks_its_instruction_and_says_to_press_next() {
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
        instruction: "Scrivi un nome per il documento".to_string(),
        detail: None,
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
    assert_eq!(
        mocks.speech_synthesizer.spoken_texts(),
        vec!["Scrivi un nome per il documento. Quando hai fatto, premi Avanti.".to_string()]
    );
}

#[test]
fn next_hides_the_desktop_app_to_look_again() {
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

    // Exercise
    ai_support_session.handle(Command::Next);

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Hidden);
}

#[test]
fn next_keeps_the_desktop_app_shown_when_screenshots_leave_it_out() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.set_shows_desktop_app(false);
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

    // Exercise
    ai_support_session.handle(Command::Next);

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Checking { told_to_wait: false, screenshot_taken: false });
}

#[test]
fn next_is_told_to_the_guidance_model() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    let manual_step = ManualStep {
        instruction: "Metti il foglio nello scanner, a faccia in giù.".to_string(),
        detail: None,
        recovery: false,
        completes_request: false,
        caution_level: None,
    };
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Manual(manual_step)));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ManualStep { .. }));

    // Exercise
    ai_support_session.handle(Command::Next);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(4));

    // Verify
    assert_eq!(mocks.guidance_model.guidance_queries()[1].reason, QueryReason::StepOutcome(StepOutcome::PressedNext));
}

#[test]
fn repeat_speaks_the_manual_step_again() {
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

    // Exercise
    ai_support_session.handle(Command::Repeat);

    // Verify
    assert_eq!(mocks.speech_synthesizer.spoken_texts().len(), 2);
}

#[test]
fn next_on_a_step_that_completes_the_request_ends_the_ai_support_session() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio accendere la stampante");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Manual(ManualStep {
        instruction: "Premi il pulsante di accensione della stampante.".to_string(),
        detail: None,
        recovery: false,
        completes_request: true,
        caution_level: None,
    })));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ManualStep { .. }));

    // Exercise
    ai_support_session.handle(Command::Next);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(4));

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Idle);
    assert_eq!(mocks.guidance_model.guidance_queries().len(), 1);
}

#[test]
fn next_on_a_step_that_completes_the_request_tells_the_guidance_conversation() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio accendere la stampante");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Manual(ManualStep {
        instruction: "Premi il pulsante di accensione della stampante.".to_string(),
        detail: None,
        recovery: false,
        completes_request: true,
        caution_level: None,
    })));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ManualStep { .. }));

    // Exercise
    ai_support_session.handle(Command::Next);

    // Verify
    assert_eq!(mocks.guidance_model.requests_completed(), 1);
}

#[test]
fn next_stops_the_voice() {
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

    // Exercise
    ai_support_session.handle(Command::Next);

    // Verify
    assert_eq!(ai_support_session.state().voice, Voice::Silent);
}

#[test]
fn a_detail_without_a_full_stop_is_ended_as_a_sentence_before_the_hint_to_press_next() {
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
        instruction: "Apri il programma dello scanner".to_string(),
        detail: Some("Si apre la finestra".to_string()),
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
    assert_eq!(
        mocks.speech_synthesizer.spoken_texts(),
        vec!["Apri il programma dello scanner. Si apre la finestra. Quando hai fatto, premi Avanti.".to_string()]
    );
}
