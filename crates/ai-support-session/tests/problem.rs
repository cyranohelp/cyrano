mod common;

use std::time::Duration;

use common::{Mocks, advance_for, advance_until};
use cyrano_ai_support_session::{
    Command, Guidance, Language, ManualStep, Phase, Problem, RequirementError, Screenshot, Step,
};

#[test]
fn a_used_up_allowance_shows_the_problem_of_the_allowance() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_failure(RequirementError::AllowanceExhausted);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Problem { .. }));

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Problem { problem: Problem::AllowanceExhausted });
}

#[test]
fn a_provider_key_refused_by_the_ai_provider_shows_that_the_user_must_check_the_key() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_failure(RequirementError::ProviderKeyRefused);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Problem { .. }));

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Problem { problem: Problem::ProviderKeyRefused });
}

#[test]
fn a_reasoning_level_refused_by_the_ai_provider_shows_that_the_user_must_choose_another() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_failure(RequirementError::ReasoningLevelRefused);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Problem { .. }));

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Problem { problem: Problem::ReasoningLevelRefused });
}

#[test]
fn a_reasoning_level_refused_by_the_ai_provider_is_said_with_what_the_user_must_do() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("I want to scan a document");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_failure(RequirementError::ReasoningLevelRefused);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::English, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Problem { .. }));

    // Verify
    assert_eq!(
        mocks.speech_synthesizer.spoken_texts(),
        vec![
            "The AI provider does not accept the reasoning level chosen for this model. Choose another in Cyrano's \
             settings."
                .to_string()
        ]
    );
}

#[test]
fn starting_an_ai_support_session_after_a_refused_reasoning_level_does_not_listen_again() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_failure(RequirementError::ReasoningLevelRefused);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Problem { .. }));

    // Exercise
    ai_support_session.handle(Command::StartAiSupportSession);

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Problem { problem: Problem::ReasoningLevelRefused });
}

#[test]
fn a_revoked_sign_in_shows_that_the_user_must_sign_in_again() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_failure(RequirementError::SignedOut);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Problem { .. }));

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Problem { problem: Problem::SignedOut });
}

#[test]
fn a_family_that_lost_its_plan_shows_that_an_invitation_code_is_needed() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_failure(RequirementError::NoPlan);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Problem { .. }));

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Problem { problem: Problem::NoPlan });
}

#[test]
fn a_conversation_expired_after_a_step_shows_that_the_user_must_ask_again() {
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
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_failure(RequirementError::ConversationExpired);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ManualStep { .. }));

    // Exercise
    ai_support_session.handle(Command::Next);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Problem { .. }));

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Problem { problem: Problem::ConversationExpired });
}

#[test]
fn retry_after_an_expired_conversation_does_not_ask_the_guidance_model_again() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_failure(RequirementError::ConversationExpired);
    // What a second look would take and get, so that one would be seen.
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
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Problem { .. }));

    // Exercise
    ai_support_session.handle(Command::Retry);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(5));

    // Verify
    assert_eq!(mocks.guidance_model.guidance_queries().len(), 1);
}

#[test]
fn a_speech_recognizer_refused_as_outdated_shows_that_the_desktop_app_is_outdated() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_failure(RequirementError::DesktopAppOutdated);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    ai_support_session.advance();

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Problem { problem: Problem::DesktopAppOutdated });
}

#[test]
fn retry_after_a_used_up_allowance_does_not_ask_the_guidance_model_again() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_failure(RequirementError::AllowanceExhausted);
    // What a second look would take and get, so that one would be seen.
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
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Problem { .. }));

    // Exercise
    ai_support_session.handle(Command::Retry);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(5));

    // Verify
    assert_eq!(mocks.guidance_model.guidance_queries().len(), 1);
}

#[test]
fn a_transcription_refused_for_a_used_up_allowance_while_the_user_speaks_shows_the_problem_of_the_allowance() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_failure_while_listening(&[], RequirementError::AllowanceExhausted);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(10));

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Problem { problem: Problem::AllowanceExhausted });
}

#[test]
fn starting_an_ai_support_session_after_a_used_up_allowance_does_not_listen_again() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_failure(RequirementError::AllowanceExhausted);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    ai_support_session.advance();

    // Exercise
    ai_support_session.handle(Command::StartAiSupportSession);

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Problem { problem: Problem::AllowanceExhausted });
}

#[test]
fn a_used_up_allowance_after_guidance_written_in_another_language_is_said_in_that_language() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("I want to scan a document");
    for _ in 0..2 {
        mocks.screen_capturer.push_screenshot(Screenshot {
            width: 4,
            height: 4,
            rgba: vec![0; 64].into(),
            scale_factor: 1.0,
        });
    }
    mocks.guidance_model.push_guidance_in(Language::English, Guidance::Wait);
    mocks.guidance_model.push_failure(RequirementError::AllowanceExhausted);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Problem { .. }));

    // Verify
    assert_eq!(
        mocks.speech_synthesizer.spoken_texts(),
        vec!["This month's allowance is used up. I can help you again next month.".to_string()]
    );
}

#[test]
fn close_after_a_revoked_sign_in_returns_to_idle() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_failure(RequirementError::SignedOut);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    ai_support_session.advance();

    // Exercise
    ai_support_session.handle(Command::Close);

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Idle);
}
