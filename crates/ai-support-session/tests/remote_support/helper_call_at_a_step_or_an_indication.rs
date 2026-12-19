//! A helper call that comes while the AI support session shows a step or an
//! indication rings in its place, which shows again unless the user answers.

use std::time::Duration;

use crate::common::{Mocks, advance_for, advance_until, click_at};
use cyrano_ai_support_session::{
    ClickStep, Command, Guidance, Helper, Indication, Language, ManualStep, Phase, PixelPoint, PixelRect,
    PointerSnapshot, RemoteSupportSessionState, Screenshot, Step,
};
use cyrano_scripted_helper_call_receiver::HelperCallReply;

#[test]
fn a_helper_call_at_a_click_step_rings() {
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
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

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
fn a_helper_call_at_a_click_step_tells_the_helper_that_it_rings() {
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
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    // Exercise
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();

    // Verify
    assert_eq!(mocks.helper_call_receiver.helper_call_replies(), vec![vec![HelperCallReply::Ringing]]);
}

#[test]
fn answering_a_helper_call_at_a_click_step_opens_the_remote_support_session() {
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
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(1));

    // Exercise
    ai_support_session.handle(Command::AnswerHelperCall);

    // Verify
    assert_eq!(mocks.helper_call_receiver.opened_helper_ids(), vec!["andrea-id".to_string()]);
}

#[test]
fn answering_a_helper_call_at_a_click_step_drops_the_guidance_conversation() {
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
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(1));

    // Exercise
    ai_support_session.handle(Command::AnswerHelperCall);

    // Verify
    assert_eq!(mocks.guidance_model.conversations_dropped(), 1);
}

#[test]
fn a_remote_support_session_that_answered_a_helper_call_at_a_click_step_ends_without_the_step() {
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
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(1));
    ai_support_session.handle(Command::AnswerHelperCall);

    // Exercise
    mocks.helper_call_receiver.set_remote_support_session_state(RemoteSupportSessionState::Ended);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(3));

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Idle);
}

#[test]
fn declining_a_helper_call_at_a_click_step_shows_the_step_again() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    let click_step = ClickStep {
        instruction: "Fai doppio clic qui".to_string(),
        detail: None,
        target: PixelRect { x: 28.0, y: 484.0, width: 200.0, height: 184.0 },
        recovery: false,
        completes_request: false,
        caution_level: None,
    };
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Click(click_step.clone())));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();

    // Exercise
    ai_support_session.handle(Command::DeclineHelperCall);

    // Verify
    assert_eq!(
        ai_support_session.state().phase,
        Phase::ClickStep { number: 1, step: click_step, ends_with_next_button: false }
    );
}

#[test]
fn a_helper_call_at_a_click_step_that_the_helper_hangs_up_shows_the_step_again() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    let click_step = ClickStep {
        instruction: "Fai doppio clic qui".to_string(),
        detail: None,
        target: PixelRect { x: 28.0, y: 484.0, width: 200.0, height: 184.0 },
        recovery: false,
        completes_request: false,
        caution_level: None,
    };
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Click(click_step.clone())));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();

    // Exercise
    mocks.helper_call_receiver.hang_up_helper_call();
    ai_support_session.advance();

    // Verify
    assert_eq!(
        ai_support_session.state().phase,
        Phase::ClickStep { number: 1, step: click_step, ends_with_next_button: false }
    );
}

#[test]
fn a_helper_call_at_a_click_step_that_rings_a_minute_shows_the_step_again() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    let click_step = ClickStep {
        instruction: "Fai doppio clic qui".to_string(),
        detail: None,
        target: PixelRect { x: 28.0, y: 484.0, width: 200.0, height: 184.0 },
        recovery: false,
        completes_request: false,
        caution_level: None,
    };
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Click(click_step.clone())));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();

    // Exercise
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(60));

    // Verify
    assert_eq!(
        ai_support_session.state().phase,
        Phase::ClickStep { number: 1, step: click_step, ends_with_next_button: false }
    );
}

#[test]
fn a_helper_call_missed_at_a_click_step_shows_as_missed_once_the_ai_support_session_ends() {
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
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();
    mocks.helper_call_receiver.hang_up_helper_call();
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
fn a_click_far_from_the_target_while_a_helper_call_rings_does_not_end_the_click_step() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    let click_step = ClickStep {
        instruction: "Fai doppio clic qui".to_string(),
        detail: None,
        target: PixelRect { x: 28.0, y: 484.0, width: 200.0, height: 184.0 },
        recovery: false,
        completes_request: false,
        caution_level: None,
    };
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Click(click_step.clone())));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();

    // Exercise
    click_at(&mut ai_support_session, &mocks.pointer_observer, PixelPoint { x: 900.0, y: 100.0 });
    ai_support_session.handle(Command::DeclineHelperCall);
    ai_support_session.advance();

    // Verify
    assert_eq!(
        ai_support_session.state().phase,
        Phase::ClickStep { number: 1, step: click_step, ends_with_next_button: false }
    );
}

#[test]
fn a_click_on_the_target_while_a_helper_call_rings_does_not_do_the_click_step() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    let click_step = ClickStep {
        instruction: "Fai doppio clic qui".to_string(),
        detail: None,
        target: PixelRect { x: 28.0, y: 484.0, width: 200.0, height: 184.0 },
        recovery: false,
        completes_request: false,
        caution_level: None,
    };
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Click(click_step.clone())));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();

    // Exercise
    click_at(&mut ai_support_session, &mocks.pointer_observer, PixelPoint { x: 100.0, y: 500.0 });
    ai_support_session.handle(Command::DeclineHelperCall);
    ai_support_session.advance();

    // Verify
    assert_eq!(
        ai_support_session.state().phase,
        Phase::ClickStep { number: 1, step: click_step, ends_with_next_button: false }
    );
}

#[test]
fn a_press_made_before_a_helper_call_rang_at_a_click_step_and_released_while_it_rang_is_not_a_click() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    let click_step = ClickStep {
        instruction: "Fai doppio clic qui".to_string(),
        detail: None,
        target: PixelRect { x: 28.0, y: 484.0, width: 200.0, height: 184.0 },
        recovery: false,
        completes_request: false,
        caution_level: None,
    };
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Click(click_step.clone())));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    mocks.pointer_observer.set(PointerSnapshot {
        position: PixelPoint { x: 900.0, y: 100.0 },
        primary_button_down: false,
        other_button_down: false,
        press_counts: None,
    });
    ai_support_session.advance();

    // Exercise
    mocks.pointer_observer.set(PointerSnapshot {
        position: PixelPoint { x: 900.0, y: 100.0 },
        primary_button_down: true,
        other_button_down: false,
        press_counts: None,
    });
    ai_support_session.advance();
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();
    mocks.pointer_observer.set(PointerSnapshot {
        position: PixelPoint { x: 900.0, y: 100.0 },
        primary_button_down: false,
        other_button_down: false,
        press_counts: None,
    });
    ai_support_session.advance();
    ai_support_session.handle(Command::DeclineHelperCall);
    ai_support_session.advance();

    // Verify
    assert_eq!(
        ai_support_session.state().phase,
        Phase::ClickStep { number: 1, step: click_step, ends_with_next_button: false }
    );
}

#[test]
fn the_time_a_helper_call_rings_at_a_click_step_does_not_count_towards_its_five_minutes() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    let click_step = ClickStep {
        instruction: "Fai doppio clic qui".to_string(),
        detail: None,
        target: PixelRect { x: 28.0, y: 484.0, width: 200.0, height: 184.0 },
        recovery: false,
        completes_request: false,
        caution_level: None,
    };
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Click(click_step.clone())));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    // Exercise
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(4 * 60));
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(60));
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(50));

    // Verify
    assert_eq!(
        ai_support_session.state().phase,
        Phase::ClickStep { number: 1, step: click_step, ends_with_next_button: false }
    );
}

#[test]
fn declining_a_helper_call_at_a_click_step_does_not_speak_the_instruction_again_at_once() {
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
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(20));
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(10));

    // Exercise
    ai_support_session.handle(Command::DeclineHelperCall);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(4));

    // Verify
    assert_eq!(mocks.speech_synthesizer.spoken_texts().len(), 1);
}

#[test]
fn a_helper_call_at_a_manual_step_rings() {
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
fn declining_a_helper_call_at_a_manual_step_shows_the_step_again() {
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
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ManualStep { .. }));
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();

    // Exercise
    ai_support_session.handle(Command::DeclineHelperCall);

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::ManualStep { number: 1, step: manual_step });
}

#[test]
fn answering_a_helper_call_at_a_manual_step_opens_the_remote_support_session() {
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
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(1));

    // Exercise
    ai_support_session.handle(Command::AnswerHelperCall);

    // Verify
    assert_eq!(mocks.helper_call_receiver.opened_helper_ids(), vec!["andrea-id".to_string()]);
}

#[test]
fn a_helper_call_at_an_indication_rings() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Dov'è il pulsante per salvare?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Indication(Indication {
        text: "È questo qui".to_string(),
        detail: None,
        target: PixelRect { x: 900.0, y: 100.0, width: 40.0, height: 40.0 },
        caution_level: None,
        suggested_actions: Vec::new(),
    }));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Indication { .. }));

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
fn declining_a_helper_call_at_an_indication_shows_the_indication_again() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Dov'è il pulsante per salvare?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    let indication = Indication {
        text: "È questo qui".to_string(),
        detail: None,
        target: PixelRect { x: 900.0, y: 100.0, width: 40.0, height: 40.0 },
        caution_level: None,
        suggested_actions: Vec::new(),
    };
    mocks.guidance_model.push_guidance(Guidance::Indication(indication.clone()));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Indication { .. }));
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();

    // Exercise
    ai_support_session.handle(Command::DeclineHelperCall);

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Indication { indication });
}

#[test]
fn a_helper_call_at_an_indication_that_the_helper_hangs_up_shows_the_indication_again() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Dov'è il pulsante per salvare?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    let indication = Indication {
        text: "È questo qui".to_string(),
        detail: None,
        target: PixelRect { x: 900.0, y: 100.0, width: 40.0, height: 40.0 },
        caution_level: None,
        suggested_actions: Vec::new(),
    };
    mocks.guidance_model.push_guidance(Guidance::Indication(indication.clone()));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Indication { .. }));
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();

    // Exercise
    mocks.helper_call_receiver.hang_up_helper_call();
    ai_support_session.advance();

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Indication { indication });
}

#[test]
fn a_click_while_a_helper_call_rings_at_an_indication_does_not_end_the_indication() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Dov'è il pulsante per salvare?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    let indication = Indication {
        text: "È questo qui".to_string(),
        detail: None,
        target: PixelRect { x: 900.0, y: 100.0, width: 40.0, height: 40.0 },
        caution_level: None,
        suggested_actions: Vec::new(),
    };
    mocks.guidance_model.push_guidance(Guidance::Indication(indication.clone()));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Indication { .. }));
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();

    // Exercise
    click_at(&mut ai_support_session, &mocks.pointer_observer, PixelPoint { x: 300.0, y: 500.0 });
    ai_support_session.handle(Command::DeclineHelperCall);
    ai_support_session.advance();

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Indication { indication });
}

#[test]
fn answering_a_helper_call_at_an_indication_opens_the_remote_support_session() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Dov'è il pulsante per salvare?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Indication(Indication {
        text: "È questo qui".to_string(),
        detail: None,
        target: PixelRect { x: 900.0, y: 100.0, width: 40.0, height: 40.0 },
        caution_level: None,
        suggested_actions: Vec::new(),
    }));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Indication { .. }));
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(1));

    // Exercise
    ai_support_session.handle(Command::AnswerHelperCall);

    // Verify
    assert_eq!(mocks.helper_call_receiver.opened_helper_ids(), vec!["andrea-id".to_string()]);
}

#[test]
fn a_press_made_before_a_helper_call_rang_at_an_indication_and_released_while_it_rang_does_not_end_the_indication() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Dov'è il pulsante per salvare?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    let indication = Indication {
        text: "È questo qui".to_string(),
        detail: None,
        target: PixelRect { x: 900.0, y: 100.0, width: 40.0, height: 40.0 },
        caution_level: None,
        suggested_actions: Vec::new(),
    };
    mocks.guidance_model.push_guidance(Guidance::Indication(indication.clone()));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Indication { .. }));
    mocks.pointer_observer.set(PointerSnapshot {
        position: PixelPoint { x: 300.0, y: 500.0 },
        primary_button_down: false,
        other_button_down: false,
        press_counts: None,
    });
    ai_support_session.advance();

    // Exercise
    mocks.pointer_observer.set(PointerSnapshot {
        position: PixelPoint { x: 300.0, y: 500.0 },
        primary_button_down: true,
        other_button_down: false,
        press_counts: None,
    });
    ai_support_session.advance();
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();
    mocks.pointer_observer.set(PointerSnapshot {
        position: PixelPoint { x: 300.0, y: 500.0 },
        primary_button_down: false,
        other_button_down: false,
        press_counts: None,
    });
    ai_support_session.advance();
    ai_support_session.handle(Command::DeclineHelperCall);
    ai_support_session.advance();

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Indication { indication });
}
