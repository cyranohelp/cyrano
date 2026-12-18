mod common;

use std::time::Duration;

use common::{Mocks, advance_for, advance_until};
use cyrano_ai_support_session::{
    Command, Guidance, Language, ManualStep, Phase, Problem, QueryReason, RequirementError, Screenshot, Step,
    StepOutcome,
};

#[test]
fn the_queries_of_one_ai_support_session_go_to_one_conversation() {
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
        instruction: "Metti il foglio nello scanner.".to_string(),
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
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(4));

    // Verify
    let conversations = mocks.guidance_model.conversations();
    assert_eq!(conversations.len(), 1);
    assert_eq!(conversations[0].len(), 2);
}

#[test]
fn a_new_ai_support_session_starts_a_new_conversation_with_the_new_request() {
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
    for _ in 0..2 {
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
    ai_support_session.handle(Command::Cancel);

    // Exercise
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ManualStep { .. }));

    // Verify
    let conversations = mocks.guidance_model.conversations();
    assert_eq!(conversations.len(), 2);
    assert!(matches!(
        &conversations[1][0].reason,
        QueryReason::Request { request, .. } if request.text() == "Voglio stampare"
    ));
}

#[test]
fn after_a_wait_the_guidance_model_is_told_that_the_wait_is_over() {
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
    assert_eq!(mocks.guidance_model.guidance_queries()[1].reason, QueryReason::WaitOver);
}

#[test]
fn retry_after_a_failure_tells_the_guidance_model_again_what_the_user_did() {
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
        instruction: "Metti il foglio nello scanner.".to_string(),
        detail: None,
        recovery: false,
        completes_request: false,
        caution_level: None,
    })));
    mocks.guidance_model.push_failure(RequirementError::new("HTTP 500"));
    mocks.guidance_model.push_guidance(Guidance::Done { message: None, announce: true });

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ManualStep { .. }));
    ai_support_session.handle(Command::Next);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| *phase == Phase::Problem { problem: Problem::Other });

    // Exercise
    ai_support_session.handle(Command::Retry);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| *phase == Phase::Done { message: None });

    // Verify
    let conversations = mocks.guidance_model.conversations();
    assert_eq!(conversations.len(), 1);
    assert_eq!(conversations[0][2].reason, QueryReason::StepOutcome(StepOutcome::PressedNext));
}
