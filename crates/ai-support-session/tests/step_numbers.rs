mod common;

use common::{Mocks, advance_until, click_at};
use cyrano_ai_support_session::{
    ClickStep, Command, Guidance, Language, ManualStep, Phase, PixelPoint, PixelRect, Screenshot, Step,
};

#[test]
fn a_step_after_a_click_inside_the_target_has_the_next_number() {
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
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    // Exercise
    click_at(&mut ai_support_session, &mocks.pointer_observer, PixelPoint { x: 120.0, y: 120.0 });
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ManualStep { .. }));

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::ManualStep { number: 2, .. }));
}

#[test]
fn a_recovery_step_after_a_click_near_the_target_keeps_the_number_of_the_step_it_recovers() {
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
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Click(ClickStep {
        instruction: "Clicca su «Annulla»".to_string(),
        detail: Some("Niente di grave: chiudiamo questa finestra e riproviamo.".to_string()),
        target: PixelRect { x: 600.0, y: 400.0, width: 100.0, height: 36.0 },
        recovery: true,
        completes_request: false,
        caution_level: None,
    })));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    // Exercise
    click_at(&mut ai_support_session, &mocks.pointer_observer, PixelPoint { x: 170.0, y: 110.0 });
    advance_until(
        &mut ai_support_session,
        &mocks.clock,
        |phase| matches!(phase, Phase::ClickStep { step, .. } if step.recovery),
    );

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::ClickStep { number: 1, .. }));
}

#[test]
fn a_step_after_a_completed_recovery_step_keeps_the_number_of_the_step_it_recovered() {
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
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Click(ClickStep {
        instruction: "Clicca su «Annulla»".to_string(),
        detail: None,
        target: PixelRect { x: 600.0, y: 400.0, width: 100.0, height: 36.0 },
        recovery: true,
        completes_request: false,
        caution_level: None,
    })));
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
    click_at(&mut ai_support_session, &mocks.pointer_observer, PixelPoint { x: 170.0, y: 110.0 });
    advance_until(
        &mut ai_support_session,
        &mocks.clock,
        |phase| matches!(phase, Phase::ClickStep { step, .. } if step.recovery),
    );

    // Exercise
    click_at(&mut ai_support_session, &mocks.pointer_observer, PixelPoint { x: 650.0, y: 410.0 });
    advance_until(
        &mut ai_support_session,
        &mocks.clock,
        |phase| matches!(phase, Phase::ClickStep { step, .. } if step.detail.is_some()),
    );

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::ClickStep { number: 1, .. }));
}
