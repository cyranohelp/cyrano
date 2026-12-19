mod common;

use std::time::Duration;

use common::{Mocks, advance_for, advance_until, click_at, right_click_at};
use cyrano_ai_support_session::{
    ClickStep, Command, Guidance, Language, Phase, PixelPoint, PixelRect, PointerSnapshot, PressCounts, QueryReason,
    Screenshot, Step, StepOutcome, Voice,
};

#[test]
fn a_click_step_shows_its_instruction_as_step_one() {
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
        detail: Some("Si apre il programma dello scanner.".to_string()),
        target: PixelRect { x: 28.0, y: 484.0, width: 200.0, height: 184.0 },
        recovery: false,
        completes_request: false,
        caution_level: None,
    };
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Click(click_step.clone())));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(300));

    // Verify
    assert_eq!(
        ai_support_session.state().phase,
        Phase::ClickStep { number: 1, step: click_step, ends_with_next_button: false }
    );
}

#[test]
fn a_click_step_speaks_its_instruction_and_detail() {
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
        detail: Some("Si apre il programma dello scanner.".to_string()),
        target: PixelRect { x: 28.0, y: 484.0, width: 200.0, height: 184.0 },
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
        vec!["Fai doppio clic qui. Si apre il programma dello scanner.".to_string()]
    );
}

#[test]
fn a_click_inside_the_target_hides_the_desktop_app_to_look_again() {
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
    click_at(&mut ai_support_session, &mocks.pointer_observer, PixelPoint { x: 120.0, y: 110.0 });

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Hidden);
}

#[test]
fn a_click_inside_the_target_is_told_to_the_guidance_model_as_inside() {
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
        instruction: "Clicca su «Scansiona»".to_string(),
        detail: None,
        target: PixelRect { x: 100.0, y: 100.0, width: 50.0, height: 20.0 },
        recovery: false,
        completes_request: false,
        caution_level: None,
    };
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Click(click_step)));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    // Exercise
    click_at(&mut ai_support_session, &mocks.pointer_observer, PixelPoint { x: 120.0, y: 110.0 });
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(4));

    // Verify
    assert_eq!(
        mocks.guidance_model.guidance_queries()[1].reason,
        QueryReason::StepOutcome(StepOutcome::ClickedInsideTarget)
    );
}

#[test]
fn a_right_click_inside_the_target_is_told_to_the_guidance_model_as_inside() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio cancellare questo file");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Click(ClickStep {
        instruction: "Fai clic con il tasto destro sul file".to_string(),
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
    right_click_at(&mut ai_support_session, &mocks.pointer_observer, PixelPoint { x: 120.0, y: 110.0 });
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(4));

    // Verify
    assert_eq!(
        mocks.guidance_model.guidance_queries()[1].reason,
        QueryReason::StepOutcome(StepOutcome::ClickedInsideTarget)
    );
}

#[test]
fn a_click_inside_the_ring_around_the_target_is_told_to_the_guidance_model_as_inside() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 2.0,
    });
    let click_step = ClickStep {
        instruction: "Clicca su «Scansiona»".to_string(),
        detail: None,
        target: PixelRect { x: 100.0, y: 100.0, width: 50.0, height: 20.0 },
        recovery: false,
        completes_request: false,
        caution_level: None,
    };
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Click(click_step)));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    // Exercise
    click_at(&mut ai_support_session, &mocks.pointer_observer, PixelPoint { x: 170.0, y: 110.0 });
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(4));

    // Verify
    assert_eq!(
        mocks.guidance_model.guidance_queries()[1].reason,
        QueryReason::StepOutcome(StepOutcome::ClickedInsideTarget)
    );
}

#[test]
fn a_click_near_the_target_beyond_its_ring_is_told_to_the_guidance_model_as_inside() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 2.0,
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
    click_at(&mut ai_support_session, &mocks.pointer_observer, PixelPoint { x: 220.0, y: 110.0 });
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(4));

    // Verify
    assert_eq!(
        mocks.guidance_model.guidance_queries()[1].reason,
        QueryReason::StepOutcome(StepOutcome::ClickedInsideTarget)
    );
}

#[test]
fn a_click_far_from_the_target_ends_the_ai_support_session() {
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
        target: PixelRect { x: 100.0, y: 100.0, width: 50.0, height: 50.0 },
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
    click_at(&mut ai_support_session, &mocks.pointer_observer, PixelPoint { x: 300.0, y: 300.0 });
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(4));

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Idle);
}

#[test]
fn a_click_far_from_the_target_sends_nothing_more_to_the_guidance_model() {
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
        target: PixelRect { x: 100.0, y: 100.0, width: 50.0, height: 50.0 },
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
    click_at(&mut ai_support_session, &mocks.pointer_observer, PixelPoint { x: 300.0, y: 300.0 });
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(4));

    // Verify
    assert_eq!(mocks.guidance_model.guidance_queries().len(), 1);
}

#[test]
fn a_click_far_from_the_target_stops_the_voice() {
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
        target: PixelRect { x: 100.0, y: 100.0, width: 50.0, height: 50.0 },
        recovery: false,
        completes_request: false,
        caution_level: None,
    })));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));
    let stops_before_the_click = mocks.speech_synthesizer.stops();

    // Exercise
    click_at(&mut ai_support_session, &mocks.pointer_observer, PixelPoint { x: 300.0, y: 300.0 });
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(4));

    // Verify
    assert_eq!(mocks.speech_synthesizer.stops(), stops_before_the_click + 1);
}

#[test]
fn a_click_on_the_panel_is_not_taken_for_the_users_click() {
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
    ai_support_session.handle(Command::SetPanelArea(PixelRect { x: 1600.0, y: 1100.0, width: 880.0, height: 400.0 }));
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    // Exercise
    click_at(&mut ai_support_session, &mocks.pointer_observer, PixelPoint { x: 1700.0, y: 1200.0 });

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::ClickStep { .. }));
}

#[test]
fn a_press_on_the_panel_released_after_the_panel_moved_away_is_not_taken_for_the_users_click() {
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
    ai_support_session.handle(Command::SetPanelArea(PixelRect { x: 1600.0, y: 1100.0, width: 880.0, height: 400.0 }));
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    // Exercise
    let on_the_panel = PixelPoint { x: 1700.0, y: 1200.0 };
    for primary_button_down in [false, true] {
        mocks.pointer_observer.set(PointerSnapshot {
            position: on_the_panel,
            primary_button_down,
            other_button_down: false,
            press_counts: None,
        });
        ai_support_session.advance();
    }
    ai_support_session.handle(Command::SetPanelArea(PixelRect { x: 200.0, y: 140.0, width: 880.0, height: 400.0 }));
    mocks.pointer_observer.set(PointerSnapshot {
        position: on_the_panel,
        primary_button_down: false,
        other_button_down: false,
        press_counts: None,
    });
    ai_support_session.advance();

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::ClickStep { .. }));
}

#[test]
fn a_click_made_between_two_polls_of_the_pointer_inside_the_target_hides_the_desktop_app_to_look_again() {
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
    mocks.pointer_observer.set(PointerSnapshot {
        position: PixelPoint { x: 120.0, y: 110.0 },
        primary_button_down: false,
        other_button_down: false,
        press_counts: Some(PressCounts { primary: 41, other: 7 }),
    });

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));
    // The step's first poll of the pointer, which sees the counts before the
    // click.
    ai_support_session.advance();

    // Exercise
    mocks.pointer_observer.set(PointerSnapshot {
        position: PixelPoint { x: 120.0, y: 110.0 },
        primary_button_down: false,
        other_button_down: false,
        press_counts: Some(PressCounts { primary: 42, other: 7 }),
    });
    ai_support_session.advance();

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Hidden);
}

#[test]
fn a_click_made_between_two_polls_of_the_pointer_on_the_panel_is_not_taken_for_the_users_click() {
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
    mocks.pointer_observer.set(PointerSnapshot {
        position: PixelPoint { x: 120.0, y: 110.0 },
        primary_button_down: false,
        other_button_down: false,
        press_counts: Some(PressCounts { primary: 41, other: 7 }),
    });

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::SetPanelArea(PixelRect { x: 100.0, y: 90.0, width: 400.0, height: 200.0 }));
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));
    // The step's first poll of the pointer, which sees the counts before the
    // click.
    ai_support_session.advance();

    // Exercise
    mocks.pointer_observer.set(PointerSnapshot {
        position: PixelPoint { x: 120.0, y: 110.0 },
        primary_button_down: false,
        other_button_down: false,
        press_counts: Some(PressCounts { primary: 42, other: 7 }),
    });
    ai_support_session.advance();

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::ClickStep { .. }));
}

#[test]
fn releasing_a_button_held_before_the_step_appeared_is_not_a_click() {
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
    mocks.pointer_observer.set(PointerSnapshot {
        position: PixelPoint { x: 120.0, y: 110.0 },
        primary_button_down: true,
        other_button_down: false,
        press_counts: None,
    });

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));
    ai_support_session.advance();

    // Exercise
    mocks.pointer_observer.set(PointerSnapshot {
        position: PixelPoint { x: 120.0, y: 110.0 },
        primary_button_down: false,
        other_button_down: false,
        press_counts: None,
    });
    ai_support_session.advance();

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::ClickStep { .. }));
}

#[test]
fn the_instruction_is_spoken_again_after_twenty_five_seconds_without_a_click() {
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
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(25));

    // Verify
    assert_eq!(
        mocks.speech_synthesizer.spoken_texts(),
        vec!["Clicca su «Scansiona».".to_string(), "Clicca su «Scansiona».".to_string()]
    );
    assert_eq!(mocks.guidance_model.guidance_queries().len(), 1);
}

#[test]
fn the_instruction_is_not_spoken_again_before_twenty_five_seconds() {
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
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(24_900));

    // Verify
    assert_eq!(mocks.speech_synthesizer.spoken_texts().len(), 1);
}

#[test]
fn repeat_speaks_the_instruction_again() {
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
        detail: Some("Lo scanner inizia a lavorare.".to_string()),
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
    ai_support_session.handle(Command::Repeat);

    // Verify
    assert_eq!(mocks.speech_synthesizer.spoken_texts().len(), 2);
    assert_eq!(mocks.speech_synthesizer.spoken_texts()[1], "Clicca su «Scansiona». Lo scanner inizia a lavorare.");
}

#[test]
fn a_click_inside_the_target_of_a_step_that_completes_the_request_ends_the_ai_support_session() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Come chiudo questa finestra?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Click(ClickStep {
        instruction: "Clicca sulla croce".to_string(),
        detail: None,
        target: PixelRect { x: 100.0, y: 100.0, width: 20.0, height: 20.0 },
        recovery: false,
        completes_request: true,
        caution_level: None,
    })));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    // Exercise
    click_at(&mut ai_support_session, &mocks.pointer_observer, PixelPoint { x: 110.0, y: 110.0 });
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(4));

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Idle);
    assert_eq!(mocks.guidance_model.guidance_queries().len(), 1);
}

#[test]
fn a_click_inside_the_target_of_a_step_that_completes_the_request_tells_the_guidance_conversation() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Come chiudo questa finestra?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Click(ClickStep {
        instruction: "Clicca sulla croce".to_string(),
        detail: None,
        target: PixelRect { x: 100.0, y: 100.0, width: 20.0, height: 20.0 },
        recovery: false,
        completes_request: true,
        caution_level: None,
    })));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    // Exercise
    click_at(&mut ai_support_session, &mocks.pointer_observer, PixelPoint { x: 110.0, y: 110.0 });
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(4));

    // Verify
    assert_eq!(mocks.guidance_model.requests_completed(), 1);
}

#[test]
fn cancelling_at_a_step_that_completes_the_request_does_not_tell_the_guidance_conversation() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Come chiudo questa finestra?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Click(ClickStep {
        instruction: "Clicca sulla croce".to_string(),
        detail: None,
        target: PixelRect { x: 100.0, y: 100.0, width: 20.0, height: 20.0 },
        recovery: false,
        completes_request: true,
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
    assert_eq!(mocks.guidance_model.requests_completed(), 0);
}

#[test]
fn a_click_near_the_target_but_off_it_at_a_step_that_completes_the_request_looks_again() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Come chiudo questa finestra?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Click(ClickStep {
        instruction: "Clicca su «OK»".to_string(),
        detail: None,
        target: PixelRect { x: 100.0, y: 100.0, width: 60.0, height: 24.0 },
        recovery: false,
        completes_request: true,
        caution_level: None,
    })));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    // Exercise
    click_at(&mut ai_support_session, &mocks.pointer_observer, PixelPoint { x: 90.0, y: 112.0 });
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(4));

    // Verify
    assert_eq!(mocks.guidance_model.guidance_queries().len(), 2);
}

#[test]
fn a_right_click_inside_the_target_of_a_step_that_completes_the_request_looks_again() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Come mando questa email?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Click(ClickStep {
        instruction: "Clicca su «Invia»".to_string(),
        detail: None,
        target: PixelRect { x: 100.0, y: 100.0, width: 20.0, height: 20.0 },
        recovery: false,
        completes_request: true,
        caution_level: None,
    })));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    // Exercise
    right_click_at(&mut ai_support_session, &mocks.pointer_observer, PixelPoint { x: 110.0, y: 110.0 });
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(4));

    // Verify
    assert_eq!(mocks.guidance_model.guidance_queries().len(), 2);
}

#[test]
fn a_click_step_left_without_a_click_for_five_minutes_ends_the_ai_support_session() {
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
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(5 * 60));

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Idle);
}

#[test]
fn a_click_step_left_without_a_click_for_five_minutes_stops_the_voice() {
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
    let stops_before_the_time_limit = mocks.speech_synthesizer.stops();

    // Exercise
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(5 * 60));

    // Verify
    assert_eq!(mocks.speech_synthesizer.stops(), stops_before_the_time_limit + 1);
}

#[test]
fn a_click_after_a_click_step_was_left_for_five_minutes_sends_nothing_to_the_guidance_model() {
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
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(5 * 60));
    click_at(&mut ai_support_session, &mocks.pointer_observer, PixelPoint { x: 120.0, y: 110.0 });
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(4));

    // Verify
    assert_eq!(mocks.guidance_model.guidance_queries().len(), 1);
}

#[test]
fn a_click_just_before_five_minutes_looks_again() {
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
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(299_900));
    click_at(&mut ai_support_session, &mocks.pointer_observer, PixelPoint { x: 120.0, y: 110.0 });
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(4));

    // Verify
    let guidance_queries = mocks.guidance_model.guidance_queries();
    assert_eq!(guidance_queries.len(), 2);
    assert_eq!(guidance_queries[1].reason, QueryReason::StepOutcome(StepOutcome::ClickedInsideTarget));
}

#[test]
fn a_click_on_the_panel_does_not_put_off_the_end_after_five_minutes() {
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
    ai_support_session.handle(Command::SetPanelArea(PixelRect { x: 1600.0, y: 1100.0, width: 880.0, height: 400.0 }));
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    // Exercise
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(4 * 60));
    click_at(&mut ai_support_session, &mocks.pointer_observer, PixelPoint { x: 1700.0, y: 1200.0 });
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(60));

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Idle);
}

#[test]
fn repeat_puts_off_the_end_of_a_click_step_left_without_a_click() {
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
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(4 * 60));
    ai_support_session.handle(Command::Repeat);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(4 * 60));

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::ClickStep { .. }));
}

// Without a pointer observer the AI support session cannot see the user's
// clicks, and a click step ends with the next button, as a manual step does.

#[test]
fn a_click_step_without_a_pointer_observer_shows_the_next_button() {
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
        instruction: "Clicca su «Scansiona»".to_string(),
        detail: None,
        target: PixelRect { x: 100.0, y: 100.0, width: 50.0, height: 20.0 },
        recovery: false,
        completes_request: false,
        caution_level: None,
    };
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Click(click_step.clone())));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session_without_pointer_observer(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(300));

    // Verify
    assert_eq!(
        ai_support_session.state().phase,
        Phase::ClickStep { number: 1, step: click_step, ends_with_next_button: true }
    );
}

#[test]
fn a_click_step_without_a_pointer_observer_says_to_press_cyranos_own_next_button_after_clicking() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio installare il programma");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Click(ClickStep {
        instruction: "Clicca su «Avanti»".to_string(),
        detail: Some("L'installazione continua.".to_string()),
        target: PixelRect { x: 100.0, y: 100.0, width: 50.0, height: 20.0 },
        recovery: false,
        completes_request: false,
        caution_level: None,
    })));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session_without_pointer_observer(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(300));

    // Verify
    assert_eq!(
        mocks.speech_synthesizer.spoken_texts(),
        vec![
            "Clicca su «Avanti». L'installazione continua. Quando hai fatto clic, premi il mio pulsante Avanti."
                .to_string()
        ]
    );
}

#[test]
fn a_click_step_written_in_english_for_an_italian_desktop_app_names_the_next_button_as_the_panel_shows_it() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("I want to scan a document");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance_in(
        Language::English,
        Guidance::Step(Step::Click(ClickStep {
            instruction: "Click “Scan”".to_string(),
            detail: None,
            target: PixelRect { x: 100.0, y: 100.0, width: 50.0, height: 20.0 },
            recovery: false,
            completes_request: false,
            caution_level: None,
        })),
    );

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session_without_pointer_observer(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(300));

    // Verify
    assert_eq!(
        mocks.speech_synthesizer.spoken_texts(),
        vec!["Click “Scan”. When you've clicked, press my Avanti button.".to_string()]
    );
}

#[test]
fn a_click_step_that_ends_with_the_next_button_is_not_spoken_again_after_twenty_five_seconds() {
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
    let mut ai_support_session = mocks.ai_support_session_without_pointer_observer(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    // Exercise
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(60));

    // Verify
    assert_eq!(
        mocks.speech_synthesizer.spoken_texts(),
        vec!["Clicca su «Scansiona». Quando hai fatto clic, premi il mio pulsante Avanti.".to_string()]
    );
}

#[test]
fn a_click_step_that_ends_with_the_next_button_still_shows_after_ten_minutes() {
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
    let mut ai_support_session = mocks.ai_support_session_without_pointer_observer(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    // Exercise
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(10 * 60));

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::ClickStep { ends_with_next_button: true, .. }));
}

#[test]
fn repeat_speaks_the_instruction_and_the_hint_to_press_next_again() {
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
    let mut ai_support_session = mocks.ai_support_session_without_pointer_observer(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    // Exercise
    ai_support_session.handle(Command::Repeat);

    // Verify
    assert_eq!(
        mocks.speech_synthesizer.spoken_texts(),
        vec![
            "Clicca su «Scansiona». Quando hai fatto clic, premi il mio pulsante Avanti.".to_string(),
            "Clicca su «Scansiona». Quando hai fatto clic, premi il mio pulsante Avanti.".to_string(),
        ]
    );
}

#[test]
fn next_at_a_click_step_without_a_pointer_observer_hides_the_desktop_app_to_look_again() {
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
    let mut ai_support_session = mocks.ai_support_session_without_pointer_observer(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    // Exercise
    ai_support_session.handle(Command::Next);

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Hidden);
}

#[test]
fn next_at_a_click_step_without_a_pointer_observer_is_told_to_the_guidance_model() {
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
    let mut ai_support_session = mocks.ai_support_session_without_pointer_observer(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    // Exercise
    ai_support_session.handle(Command::Next);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(4));

    // Verify
    assert_eq!(mocks.guidance_model.guidance_queries()[1].reason, QueryReason::StepOutcome(StepOutcome::PressedNext));
}

#[test]
fn next_at_a_click_step_that_completes_the_request_without_a_pointer_observer_ends_the_ai_support_session() {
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
        completes_request: true,
        caution_level: None,
    })));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session_without_pointer_observer(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    // Exercise
    ai_support_session.handle(Command::Next);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(4));

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Idle);
    assert_eq!(mocks.guidance_model.guidance_queries().len(), 1);
}

#[test]
fn next_at_a_click_step_that_completes_the_request_without_a_pointer_observer_tells_the_guidance_conversation() {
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
        completes_request: true,
        caution_level: None,
    })));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session_without_pointer_observer(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    // Exercise
    ai_support_session.handle(Command::Next);

    // Verify
    assert_eq!(mocks.guidance_model.requests_completed(), 1);
}

#[test]
fn next_at_a_click_step_with_a_pointer_observer_changes_nothing() {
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
    ai_support_session.handle(Command::Next);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(4));

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::ClickStep { ends_with_next_button: false, .. }));
    assert_eq!(mocks.guidance_model.guidance_queries().len(), 1);
}

#[test]
fn next_at_a_click_step_without_a_pointer_observer_stops_the_voice() {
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
    let mut ai_support_session = mocks.ai_support_session_without_pointer_observer(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    // Exercise
    ai_support_session.handle(Command::Next);

    // Verify
    assert_eq!(ai_support_session.state().voice, Voice::Silent);
}

#[test]
fn a_detail_without_a_full_stop_is_ended_as_a_sentence_before_the_hint_to_press_cyranos_own_button() {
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
        detail: Some("Lo scanner inizia a lavorare".to_string()),
        target: PixelRect { x: 100.0, y: 100.0, width: 50.0, height: 20.0 },
        recovery: false,
        completes_request: false,
        caution_level: None,
    })));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session_without_pointer_observer(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(300));

    // Verify
    assert_eq!(
        mocks.speech_synthesizer.spoken_texts(),
        vec![
            "Clicca su «Scansiona». Lo scanner inizia a lavorare. Quando hai fatto clic, premi il mio pulsante Avanti."
                .to_string()
        ]
    );
}
