use std::time::Duration;

use crate::common::{Mocks, advance_for, advance_until};
use cyrano_ai_support_session::{Command, Guidance, Helper, Language, ManualStep, Phase, Screenshot, Step};
use cyrano_scripted_helper_call_receiver::HelperCallReply;

#[test]
fn a_helper_call_while_listening_does_not_ring() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::Listening { .. }));
}

#[test]
fn a_helper_call_while_listening_tells_the_helper_that_the_user_is_busy() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();

    // Verify
    assert_eq!(mocks.helper_call_receiver.helper_call_replies(), vec![vec![HelperCallReply::Busy]]);
}

#[test]
fn a_helper_call_while_the_desktop_app_looks_tells_the_helper_that_the_user_is_busy() {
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
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Looking { .. }));

    // Exercise
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();

    // Verify
    assert_eq!(mocks.helper_call_receiver.helper_call_replies(), vec![vec![HelperCallReply::Busy]]);
}

#[test]
fn a_helper_call_while_the_desktop_app_checks_a_step_tells_the_helper_that_the_user_is_busy() {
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
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();

    // Verify
    assert_eq!(mocks.helper_call_receiver.helper_call_replies(), vec![vec![HelperCallReply::Busy]]);
}

#[test]
fn a_helper_call_while_busy_shows_as_missed_once_the_ai_support_session_ends() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();

    // Exercise
    ai_support_session.handle(Command::Cancel);
    ai_support_session.advance();

    // Verify
    assert_eq!(
        ai_support_session.state().phase,
        Phase::MissedCall { helper: Helper { id: "andrea-id".to_string(), name: "Andrea".to_string(), photo: None } }
    );
}

#[test]
fn a_helper_call_during_a_remote_support_session_tells_the_helper_that_the_user_is_busy() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(1));
    ai_support_session.handle(Command::AnswerHelperCall);

    // Exercise
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();

    // Verify
    assert_eq!(
        mocks.helper_call_receiver.helper_call_replies(),
        vec![vec![HelperCallReply::Ringing, HelperCallReply::Answered], vec![HelperCallReply::Busy]]
    );
}

#[test]
fn a_second_helper_call_of_the_helper_whose_call_rings_is_ignored() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();

    // Exercise
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();

    // Verify
    assert_eq!(mocks.helper_call_receiver.helper_call_replies(), vec![vec![HelperCallReply::Ringing], vec![]]);
}

#[test]
fn another_helpers_helper_call_while_one_rings_tells_them_that_the_user_is_busy() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();

    // Exercise
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "marta-id".to_string(),
        name: "Marta".to_string(),
        photo: None,
    });
    ai_support_session.advance();

    // Verify
    assert_eq!(
        mocks.helper_call_receiver.helper_call_replies(),
        vec![vec![HelperCallReply::Ringing], vec![HelperCallReply::Busy]]
    );
}

#[test]
fn another_helpers_helper_call_while_one_rings_shows_as_missed_once_the_first_is_declined() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "marta-id".to_string(),
        name: "Marta".to_string(),
        photo: None,
    });
    ai_support_session.advance();

    // Exercise
    ai_support_session.handle(Command::DeclineHelperCall);
    ai_support_session.advance();

    // Verify
    assert_eq!(
        ai_support_session.state().phase,
        Phase::MissedCall { helper: Helper { id: "marta-id".to_string(), name: "Marta".to_string(), photo: None } }
    );
}

#[test]
fn starting_an_ai_support_session_while_a_helper_call_rings_tells_the_helper_that_the_user_is_busy() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();

    // Exercise
    ai_support_session.handle(Command::StartAiSupportSession);

    // Verify
    assert_eq!(
        mocks.helper_call_receiver.helper_call_replies(),
        vec![vec![HelperCallReply::Ringing, HelperCallReply::Busy]]
    );
}

#[test]
fn a_helper_call_after_cannot_help_rings() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio fare un bonifico");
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
    advance_until(&mut ai_support_session, &mocks.clock, |phase| *phase == Phase::CannotHelp);

    // Exercise
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();

    // Verify
    assert_eq!(
        ai_support_session.state().phase,
        Phase::HelperCall { helper: Helper { id: "andrea-id".to_string(), name: "Andrea".to_string(), photo: None } }
    );
}

#[test]
fn a_helper_who_calls_again_while_another_helpers_missed_call_shows_leaves_that_missed_call_to_show_after() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "marta-id".to_string(),
        name: "Marta".to_string(),
        photo: None,
    });
    ai_support_session.advance();
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::MissedCall { .. }));
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();

    // Exercise
    ai_support_session.handle(Command::DeclineHelperCall);
    ai_support_session.advance();

    // Verify
    assert_eq!(
        ai_support_session.state().phase,
        Phase::MissedCall { helper: Helper { id: "marta-id".to_string(), name: "Marta".to_string(), photo: None } }
    );
}
