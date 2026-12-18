mod common;

use std::time::Duration;

use common::{Mocks, advance_for, advance_until, click_at};
use cyrano_ai_support_session::{
    CautionLevel, ClickStep, Command, Guidance, Language, ManualStep, Phase, PixelPoint, PixelRect, QueryReason,
    Screenshot, Step, StepOutcome,
};

#[test]
fn a_click_step_with_a_caution_is_shown_at_once() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Come pago la bolletta?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Click(ClickStep {
        instruction: "Clicca su «Paga 84,30 €»".to_string(),
        detail: Some("Attenzione: paga subito 84,30 € con la carta che finisce con 4417.".to_string()),
        target: PixelRect { x: 100.0, y: 300.0, width: 300.0, height: 60.0 },
        recovery: false,
        completes_request: false,
        caution_level: Some(CautionLevel::Confirm),
    })));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| {
        !matches!(phase, Phase::Transcribing | Phase::Looking { .. })
    });

    // Verify
    assert_eq!(
        ai_support_session.state().phase,
        Phase::ClickStep {
            number: 1,
            step: ClickStep {
                instruction: "Clicca su «Paga 84,30 €»".to_string(),
                detail: Some("Attenzione: paga subito 84,30 € con la carta che finisce con 4417.".to_string()),
                target: PixelRect { x: 100.0, y: 300.0, width: 300.0, height: 60.0 },
                recovery: false,
                completes_request: false,
                caution_level: Some(CautionLevel::Confirm),
            },
            ends_with_next_button: false,
        }
    );
}

#[test]
fn a_click_step_with_a_caution_speaks_its_warning_before_its_instruction() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Come pago la bolletta?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Click(ClickStep {
        instruction: "Clicca su «Paga 84,30 €»".to_string(),
        detail: Some("Attenzione: paga subito 84,30 € con la carta che finisce con 4417.".to_string()),
        target: PixelRect { x: 100.0, y: 300.0, width: 300.0, height: 60.0 },
        recovery: false,
        completes_request: false,
        caution_level: Some(CautionLevel::Confirm),
    })));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    // Verify
    assert_eq!(
        mocks.speech_synthesizer.spoken_texts(),
        vec![
            "Attenzione: paga subito 84,30 € con la carta che finisce con 4417. Clicca su «Paga 84,30 €».".to_string()
        ]
    );
}

#[test]
fn a_manual_step_with_a_caution_speaks_its_warning_before_its_instruction_and_how_to_say_it_is_done() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Mi chiedono un codice al telefono");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Manual(ManualStep {
        instruction: "Leggi il codice che ti è arrivato.".to_string(),
        detail: Some("Attenzione: chi ha il codice entra nel tuo conto.".to_string()),
        recovery: false,
        completes_request: true,
        caution_level: Some(CautionLevel::Danger),
    })));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ManualStep { .. }));

    // Verify
    assert_eq!(
        mocks.speech_synthesizer.spoken_texts(),
        vec![
            "Attenzione: chi ha il codice entra nel tuo conto. Leggi il codice che ti è arrivato. \
             Quando hai fatto, premi Avanti."
                .to_string()
        ]
    );
}

#[test]
fn a_click_step_with_a_caution_but_no_detail_speaks_a_warning_before_its_instruction() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Come pago la bolletta?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Click(ClickStep {
        instruction: "Clicca su «Paga 84,30 €»".to_string(),
        detail: None,
        target: PixelRect { x: 100.0, y: 300.0, width: 300.0, height: 60.0 },
        recovery: false,
        completes_request: false,
        caution_level: Some(CautionLevel::Confirm),
    })));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    // Verify
    assert_eq!(mocks.speech_synthesizer.spoken_texts(), vec!["Attenzione. Clicca su «Paga 84,30 €».".to_string()]);
}

#[test]
fn a_manual_step_with_a_caution_but_no_detail_speaks_a_warning_in_the_spoken_language() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("They're asking me for a code on the phone");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance_in(
        Language::English,
        Guidance::Step(Step::Manual(ManualStep {
            instruction: "Read out the code you received.".to_string(),
            detail: None,
            recovery: false,
            completes_request: true,
            caution_level: Some(CautionLevel::Danger),
        })),
    );

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ManualStep { .. }));

    // Verify
    assert_eq!(
        mocks.speech_synthesizer.spoken_texts(),
        vec!["Careful. Read out the code you received. When you're done, press Avanti.".to_string()]
    );
}

#[test]
fn a_click_on_the_target_of_a_step_with_a_caution_does_the_step() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Come pago la bolletta?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Click(ClickStep {
        instruction: "Clicca su «Paga 84,30 €»".to_string(),
        detail: Some("Attenzione: paga subito 84,30 € con la carta che finisce con 4417.".to_string()),
        target: PixelRect { x: 100.0, y: 300.0, width: 300.0, height: 60.0 },
        recovery: false,
        completes_request: false,
        caution_level: Some(CautionLevel::Confirm),
    })));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    // Exercise
    click_at(&mut ai_support_session, &mocks.pointer_observer, PixelPoint { x: 200.0, y: 330.0 });
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(4));

    // Verify
    let queries = mocks.guidance_model.guidance_queries();
    assert_eq!(queries[1].reason, QueryReason::StepOutcome(StepOutcome::ClickedInsideTarget));
}

#[test]
fn repeat_at_a_step_with_a_caution_speaks_its_warning_and_its_instruction_again() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Come pago la bolletta?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Click(ClickStep {
        instruction: "Clicca su «Paga 84,30 €»".to_string(),
        detail: Some("Attenzione: paga subito 84,30 € con la carta che finisce con 4417.".to_string()),
        target: PixelRect { x: 100.0, y: 300.0, width: 300.0, height: 60.0 },
        recovery: false,
        completes_request: false,
        caution_level: Some(CautionLevel::Confirm),
    })));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    // Exercise
    ai_support_session.handle(Command::Repeat);

    // Verify
    assert_eq!(
        mocks.speech_synthesizer.spoken_texts(),
        vec![
            "Attenzione: paga subito 84,30 € con la carta che finisce con 4417. Clicca su «Paga 84,30 €».".to_string(),
            "Attenzione: paga subito 84,30 € con la carta che finisce con 4417. Clicca su «Paga 84,30 €».".to_string(),
        ]
    );
}

#[test]
fn a_click_step_with_a_caution_and_without_a_pointer_observer_speaks_its_warning_its_instruction_then_the_hint() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Come pago la bolletta?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Click(ClickStep {
        instruction: "Clicca su «Paga 84,30 €»".to_string(),
        detail: Some("Attenzione: paga subito 84,30 € con la carta che finisce con 4417.".to_string()),
        target: PixelRect { x: 100.0, y: 300.0, width: 300.0, height: 60.0 },
        recovery: false,
        completes_request: false,
        caution_level: Some(CautionLevel::Confirm),
    })));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session_without_pointer_observer(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::ClickStep { .. }));

    // Verify
    assert_eq!(
        mocks.speech_synthesizer.spoken_texts(),
        vec![
            "Attenzione: paga subito 84,30 € con la carta che finisce con 4417. Clicca su «Paga 84,30 €». Quando hai \
             fatto clic, premi il mio pulsante Avanti."
                .to_string()
        ]
    );
}
