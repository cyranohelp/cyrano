//! A click step whose pointer observer's polls keep failing, as while Windows
//! hides the buttons behind a program run as an administrator: after a second
//! it ends with the next button, as without a pointer observer.

mod common;

use std::time::Duration;

use common::{Mocks, advance_for, advance_until, click_at};
use cyrano_ai_support_session::{
    ClickStep, Command, Guidance, Language, Phase, PixelPoint, PixelRect, PointerSnapshot, Screenshot, Step,
};

#[test]
fn pointer_polls_that_fail_for_a_second_at_a_click_step_show_the_next_button() {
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
    mocks.pointer_observer.fail();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(1100));

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::ClickStep { ends_with_next_button: true, .. }));
}

#[test]
fn pointer_polls_that_fail_for_half_a_second_at_a_click_step_show_no_next_button() {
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
    mocks.pointer_observer.fail();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(500));
    mocks.pointer_observer.set(PointerSnapshot {
        position: PixelPoint { x: 0.0, y: 0.0 },
        primary_button_down: false,
        other_button_down: false,
        press_counts: None,
    });
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(2));

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::ClickStep { ends_with_next_button: false, .. }));
}

#[test]
fn once_pointer_polls_fail_for_a_second_the_hint_to_press_cyranos_own_button_follows_the_instruction() {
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
    mocks.pointer_observer.fail();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(1100));
    mocks.speech_synthesizer.finish_speaking();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(100));

    // Verify
    assert_eq!(
        mocks.speech_synthesizer.spoken_texts(),
        vec!["Clicca su «Scansiona».".to_string(), "Quando hai fatto clic, premi il mio pulsante Avanti.".to_string(),]
    );
}

#[test]
fn the_hint_to_press_cyranos_own_button_waits_while_the_instruction_is_still_spoken() {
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
    mocks.pointer_observer.fail();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(1100));

    // Verify
    assert_eq!(mocks.speech_synthesizer.spoken_texts(), vec!["Clicca su «Scansiona».".to_string()]);
}

#[test]
fn a_click_step_whose_pointer_polls_fail_is_not_spoken_again_after_twenty_five_seconds() {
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
    mocks.pointer_observer.fail();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(1100));
    mocks.speech_synthesizer.finish_speaking();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(60));

    // Verify
    assert_eq!(
        mocks.speech_synthesizer.spoken_texts(),
        vec!["Clicca su «Scansiona».".to_string(), "Quando hai fatto clic, premi il mio pulsante Avanti.".to_string(),]
    );
}

#[test]
fn next_at_a_click_step_whose_pointer_polls_fail_hides_the_desktop_app_to_look_again() {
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
    mocks.pointer_observer.fail();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(1100));
    ai_support_session.handle(Command::Next);

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Hidden);
}

#[test]
fn the_next_button_stays_once_pointer_polls_succeed_again() {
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
    mocks.pointer_observer.fail();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(1100));
    mocks.pointer_observer.set(PointerSnapshot {
        position: PixelPoint { x: 0.0, y: 0.0 },
        primary_button_down: false,
        other_button_down: false,
        press_counts: None,
    });
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(2));

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::ClickStep { ends_with_next_button: true, .. }));
}

#[test]
fn a_click_seen_once_pointer_polls_succeed_again_still_ends_the_step() {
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
    mocks.pointer_observer.fail();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(1100));
    click_at(&mut ai_support_session, &mocks.pointer_observer, PixelPoint { x: 120.0, y: 110.0 });

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Hidden);
}

#[test]
fn the_hint_to_press_cyranos_own_button_is_said_once_when_pointer_polls_fail() {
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
    mocks.pointer_observer.fail();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(1100));
    mocks.speech_synthesizer.finish_speaking();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(100));
    mocks.speech_synthesizer.finish_speaking();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(2));

    // Verify
    assert_eq!(
        mocks.speech_synthesizer.spoken_texts(),
        vec!["Clicca su «Scansiona».".to_string(), "Quando hai fatto clic, premi il mio pulsante Avanti.".to_string(),]
    );
}

#[test]
fn repeat_while_the_hint_waits_says_the_step_with_the_hint_and_not_the_hint_again() {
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
    mocks.pointer_observer.fail();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(1100));
    ai_support_session.handle(Command::Repeat);
    mocks.speech_synthesizer.finish_speaking();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(2));

    // Verify
    assert_eq!(
        mocks.speech_synthesizer.spoken_texts(),
        vec![
            "Clicca su «Scansiona».".to_string(),
            "Clicca su «Scansiona». Quando hai fatto clic, premi il mio pulsante Avanti.".to_string(),
        ]
    );
}
