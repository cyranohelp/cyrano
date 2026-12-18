mod common;

use std::time::Duration;

use common::{Mocks, advance_for, advance_until};
use cyrano_ai_support_session::{Command, Guidance, Language, ManualStep, Phase, Screenshot, Step};

#[test]
fn checking_looks_again_once_two_captures_in_a_row_are_nearly_identical() {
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
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(1100));

    // Verify
    assert_eq!(mocks.guidance_model.guidance_queries().len(), 2);
}

#[test]
fn checking_looks_again_once_a_double_click_and_one_settle_interval_have_passed_when_screenshots_leave_out_the_desktop_app()
 {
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
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(790));

    // Verify
    assert_eq!(mocks.guidance_model.guidance_queries().len(), 2);
}

#[test]
fn checking_does_not_look_again_while_the_screen_keeps_changing() {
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
    for brightness in [255, 0, 255, 0, 255, 0, 255, 0, 255, 0, 255, 0] {
        mocks.screen_capturer.push_screenshot(Screenshot {
            width: 4,
            height: 4,
            rgba: vec![brightness; 64].into(),
            scale_factor: 1.0,
        });
    }

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ManualStep { .. }));

    // Exercise
    ai_support_session.handle(Command::Next);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(2900));

    // Verify
    assert_eq!(mocks.guidance_model.guidance_queries().len(), 1);
}

#[test]
fn checking_stops_waiting_for_the_screen_to_settle_after_three_seconds() {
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
    for brightness in [255, 0, 255, 0, 255, 0, 255, 0, 255, 0, 255, 0, 255, 0] {
        mocks.screen_capturer.push_screenshot(Screenshot {
            width: 4,
            height: 4,
            rgba: vec![brightness; 64].into(),
            scale_factor: 1.0,
        });
    }

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ManualStep { .. }));

    // Exercise
    ai_support_session.handle(Command::Next);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(3300));

    // Verify
    assert_eq!(mocks.guidance_model.guidance_queries().len(), 2);
}

#[test]
fn a_wait_guidance_keeps_checking() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Wait);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(300));

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::Checking { .. }));
}

#[test]
fn a_wait_guidance_does_not_look_again_before_two_seconds() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Wait);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Checking { .. }));

    // Exercise
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(1900));

    // Verify
    assert_eq!(mocks.guidance_model.guidance_queries().len(), 1);
}

#[test]
fn a_wait_guidance_looks_again_after_two_seconds() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Wait);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Checking { .. }));

    // Exercise
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(2300));

    // Verify
    assert_eq!(mocks.guidance_model.guidance_queries().len(), 2);
}

#[test]
fn four_waits_in_a_row_keep_checking() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    for _ in 0..4 {
        mocks.guidance_model.push_guidance(Guidance::Wait);
    }
    mocks.guidance_model.push_guidance(Guidance::Done { message: None, announce: true });

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| {
        matches!(phase, Phase::Done { .. } | Phase::CannotHelp)
    });

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Done { message: None });
}

#[test]
fn five_waits_in_a_row_mean_the_desktop_app_cannot_help() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    for _ in 0..5 {
        mocks.guidance_model.push_guidance(Guidance::Wait);
    }
    mocks.guidance_model.push_guidance(Guidance::Done { message: None, announce: true });

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| {
        matches!(phase, Phase::Done { .. } | Phase::CannotHelp)
    });

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::CannotHelp);
}

#[test]
fn the_twenty_fifth_step_is_shown() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    for _ in 0..25 {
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

    // Exercise
    for _ in 0..24 {
        advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ManualStep { .. }));
        ai_support_session.handle(Command::Next);
    }
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ManualStep { .. }));

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::ManualStep { number: 25, .. }));
}

#[test]
fn an_ai_support_session_that_gave_twenty_five_steps_cannot_help_further() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    for _ in 0..26 {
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

    // Exercise
    for _ in 0..25 {
        advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ManualStep { .. }));
        ai_support_session.handle(Command::Next);
    }
    advance_until(&mut ai_support_session, &mocks.clock, |phase| {
        !matches!(phase, Phase::Hidden | Phase::Checking { .. })
    });

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::CannotHelp);
}

#[test]
fn after_next_the_desktop_app_hides_while_the_screen_settles() {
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
        instruction: "Scrivi un nome per il documento.".to_string(),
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
fn once_the_screen_settled_the_desktop_app_shows_again_while_it_checks() {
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
        instruction: "Scrivi un nome per il documento.".to_string(),
        detail: None,
        recovery: false,
        completes_request: false,
        caution_level: None,
    })));
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Manual(ManualStep {
        instruction: "Premi Salva.".to_string(),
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
    advance_until(&mut ai_support_session, &mocks.clock, |phase| *phase != Phase::Hidden);

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Checking { told_to_wait: false, screenshot_taken: true });
}
