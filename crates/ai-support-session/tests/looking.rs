mod common;

use std::time::Duration;

use common::{Mocks, advance_for, advance_until};
use cyrano_ai_support_session::{
    ClickStep, Command, Guidance, Language, ManualStep, Phase, PixelRect, Problem, QueryReason, Request,
    RequirementError, Screenshot, Step,
};

#[test]
fn the_screen_is_captured_as_the_ai_support_session_starts_before_the_desktop_app_shows() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");

    // Exercise
    ai_support_session.handle(Command::StartAiSupportSession);

    // Verify
    assert_eq!(mocks.screen_capturer.captures_taken(), 1);
}

#[test]
fn the_first_look_asks_with_the_screenshot_taken_as_the_ai_support_session_started() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 1,
        height: 1,
        rgba: vec![1, 2, 3, 255].into(),
        scale_factor: 1.0,
    });
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 1,
        height: 1,
        rgba: vec![4, 5, 6, 255].into(),
        scale_factor: 1.0,
    });

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);

    // Exercise
    ai_support_session.advance();

    // Verify
    let guidance_queries = mocks.guidance_model.guidance_queries();
    assert_eq!(&guidance_queries[0].screenshot.rgba[..], &[1, 2, 3, 255]);
}

#[test]
fn the_screen_is_not_captured_as_the_ai_support_session_starts_when_the_system_would_ask_the_user() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.screen_capturer.set_would_ask_the_user(true);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");

    // Exercise
    ai_support_session.handle(Command::StartAiSupportSession);

    // Verify
    assert_eq!(mocks.screen_capturer.captures_taken(), 0);
}

#[test]
fn the_first_look_hides_the_desktop_app_when_the_system_would_have_asked_the_user_as_the_ai_support_session_started() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.screen_capturer.set_would_ask_the_user(true);
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 1,
        height: 1,
        rgba: vec![1, 2, 3, 255].into(),
        scale_factor: 1.0,
    });

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);

    // Exercise and verify
    advance_until(&mut ai_support_session, &mocks.clock, |phase| *phase == Phase::Hidden);
}

#[test]
fn the_guidance_model_receives_the_request_the_additional_instructions_and_the_screenshot() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 2,
        height: 1,
        rgba: vec![1, 2, 3, 255, 4, 5, 6, 255].into(),
        scale_factor: 2.0,
    });

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "Lo scanner è una Canon LiDE 300.");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(300));

    // Verify
    let guidance_queries = mocks.guidance_model.guidance_queries();
    assert_eq!(guidance_queries.len(), 1);
    assert_eq!(
        guidance_queries[0].reason,
        QueryReason::Request {
            request: Request::parse("Voglio scansionare un documento").unwrap(),
            additional_instructions: "Lo scanner è una Canon LiDE 300.".to_string(),
        }
    );
    assert_eq!(
        guidance_queries[0].screenshot,
        Screenshot { width: 2, height: 1, rgba: vec![1, 2, 3, 255, 4, 5, 6, 255].into(), scale_factor: 2.0 }
    );
}

#[test]
fn a_guidance_model_failure_shows_the_problem() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_failure(RequirementError::new("HTTP 500"));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);

    // Exercise and verify
    advance_until(&mut ai_support_session, &mocks.clock, |phase| *phase == Phase::Problem { problem: Problem::Other });
}

#[test]
fn retry_after_a_guidance_model_failure_looks_at_the_screen_again() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_failure(RequirementError::new("HTTP 500"));
    mocks.guidance_model.push_guidance(Guidance::Done { message: None, announce: true });

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| *phase == Phase::Problem { problem: Problem::Other });

    // Exercise
    ai_support_session.handle(Command::Retry);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| *phase == Phase::Done { message: None });

    // Verify
    assert_eq!(mocks.guidance_model.guidance_queries().len(), 2);
}

#[test]
fn a_screen_capture_failure_shows_the_problem() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_failure(RequirementError::new("screen recording is not allowed"));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);

    // Exercise and verify
    advance_until(&mut ai_support_session, &mocks.clock, |phase| *phase == Phase::Problem { problem: Problem::Other });
}

#[test]
fn a_screen_that_the_user_did_not_share_shows_that_it_was_not_shared() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.screen_capturer.set_would_ask_the_user(true);
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_failure(RequirementError::ScreenNotShared);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);

    // Exercise and verify
    advance_until(&mut ai_support_session, &mocks.clock, |phase| {
        *phase == Phase::Problem { problem: Problem::ScreenNotShared }
    });
}

#[test]
fn another_screen_shared_than_the_primary_display_shows_that_the_other_screen_was_shared() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.screen_capturer.set_would_ask_the_user(true);
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_failure(RequirementError::OtherScreenShared);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);

    // Exercise and verify
    advance_until(&mut ai_support_session, &mocks.clock, |phase| {
        *phase == Phase::Problem { problem: Problem::OtherScreenShared }
    });
}

#[test]
fn retry_after_the_screen_was_not_shared_captures_it_again_and_asks_the_guidance_model() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.screen_capturer.set_would_ask_the_user(true);
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_failure(RequirementError::ScreenNotShared);
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 1,
        height: 1,
        rgba: vec![1, 2, 3, 255].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Done { message: None, announce: true });

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| {
        *phase == Phase::Problem { problem: Problem::ScreenNotShared }
    });

    // Exercise
    ai_support_session.handle(Command::Retry);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| *phase == Phase::Done { message: None });

    // Verify
    assert_eq!(&mocks.guidance_model.guidance_queries()[0].screenshot.rgba[..], &[1, 2, 3, 255]);
}

#[test]
fn a_click_during_the_first_look_asks_the_user_to_wait() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Looking { .. }));

    // Exercise
    ai_support_session.handle(Command::ClickDuringLook);

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::Looking { told_to_wait: true, .. }));
}

#[test]
fn clicks_during_a_look_say_to_wait_once() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Looking { .. }));
    let spoken_before = mocks.speech_synthesizer.spoken_texts().len();

    // Exercise
    ai_support_session.handle(Command::ClickDuringLook);
    ai_support_session.handle(Command::ClickDuringLook);

    // Verify
    assert_eq!(
        mocks.speech_synthesizer.spoken_texts()[spoken_before..],
        ["Un momento, sto ancora guardando lo schermo: aspetta la mia risposta.".to_string()]
    );
}

#[test]
fn a_look_after_a_step_starts_without_asking_to_wait() {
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
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Looking { .. }));
    ai_support_session.handle(Command::ClickDuringLook);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ManualStep { .. }));

    // Exercise
    ai_support_session.handle(Command::Next);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Checking { .. }));

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::Checking { told_to_wait: false, .. }));
}

#[test]
fn an_answer_after_the_user_pressed_a_key_during_its_look_is_asked_again_as_out_of_date() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    for _ in 0..2 {
        mocks.guidance_model.push_guidance(Guidance::Step(Step::Click(ClickStep {
            instruction: "Clicca su «Scansiona»".to_string(),
            detail: None,
            target: PixelRect { x: 100.0, y: 100.0, width: 50.0, height: 20.0 },
            recovery: false,
            completes_request: false,
            caution_level: None,
        })));
    }
    mocks.key_observer.set_since_last_key_press(Some(Duration::ZERO));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);

    // Exercise
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Checking { .. }));
    mocks.key_observer.set_since_last_key_press(None);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    // Verify
    let guidance_queries = mocks.guidance_model.guidance_queries();
    assert_eq!(guidance_queries.len(), 2);
    assert_eq!(guidance_queries[1].reason, QueryReason::AnswerOutdated);
}

#[test]
fn after_two_out_of_date_answers_the_next_one_is_shown_as_it_is() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    for _ in 0..3 {
        mocks.guidance_model.push_guidance(Guidance::Step(Step::Click(ClickStep {
            instruction: "Clicca su «Scansiona»".to_string(),
            detail: None,
            target: PixelRect { x: 100.0, y: 100.0, width: 50.0, height: 20.0 },
            recovery: false,
            completes_request: false,
            caution_level: None,
        })));
    }
    mocks.key_observer.set_since_last_key_press(Some(Duration::ZERO));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);

    // Exercise
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    // Verify
    assert_eq!(mocks.guidance_model.guidance_queries().len(), 3);
}

#[test]
fn an_answer_with_no_input_since_its_query_is_shown_at_once() {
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
    mocks.key_observer.set_since_last_key_press(Some(Duration::from_secs(3600)));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);

    // Exercise
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    // Verify
    assert_eq!(mocks.guidance_model.guidance_queries().len(), 1);
}

#[test]
fn a_click_while_the_screen_settles_after_a_step_asks_nothing() {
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
    let spoken_before = mocks.speech_synthesizer.spoken_texts().len();

    // Exercise
    ai_support_session.handle(Command::ClickDuringLook);

    // Verify
    assert_eq!(mocks.speech_synthesizer.spoken_texts().len(), spoken_before);
}

#[test]
fn after_a_step_the_screen_is_not_captured_within_a_double_click() {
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
    let captures_before = mocks.screen_capturer.captures_taken();

    // Exercise
    ai_support_session.handle(Command::Next);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(450));

    // Verify
    assert_eq!(mocks.screen_capturer.captures_taken(), captures_before);
}
