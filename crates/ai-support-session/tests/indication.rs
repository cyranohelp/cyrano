mod common;

use std::time::Duration;

use common::{Mocks, advance_for, advance_until, click_at};
use cyrano_ai_support_session::{
    CautionLevel, ClickStep, Command, Guidance, Indication, Language, Phase, PixelPoint, PixelRect, PointerSnapshot,
    QueryReason, Request, RequirementError, Screenshot, StepOutcome, SuggestedAction,
};

#[test]
fn an_indication_shows_where_the_thing_is() {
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
        detail: Some("Il pulsante per salvare il file.".to_string()),
        target: PixelRect { x: 900.0, y: 100.0, width: 40.0, height: 40.0 },
        caution_level: None,
        suggested_actions: Vec::new(),
    }));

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
        Phase::Indication {
            indication: Indication {
                text: "È questo qui".to_string(),
                detail: Some("Il pulsante per salvare il file.".to_string()),
                target: PixelRect { x: 900.0, y: 100.0, width: 40.0, height: 40.0 },
                caution_level: None,
                suggested_actions: Vec::new(),
            },
        }
    );
}

#[test]
fn an_indication_is_spoken_once_the_panel_shows_it() {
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
        detail: Some("Il pulsante per salvare il file.".to_string()),
        target: PixelRect { x: 900.0, y: 100.0, width: 40.0, height: 40.0 },
        caution_level: None,
        suggested_actions: Vec::new(),
    }));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Indication { .. }));
    ai_support_session.handle(Command::ShowIndicationPage {
        detail_page: Some("Il pulsante per salvare il file.".to_string()),
        page_index: 0,
        page_count: 1,
    });

    // Verify
    assert_eq!(
        mocks.speech_synthesizer.spoken_texts(),
        vec!["È questo qui. Il pulsante per salvare il file.".to_string()]
    );
}

#[test]
fn an_indication_is_not_spoken_before_the_panel_shows_it() {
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
        detail: Some("Il pulsante per salvare il file.".to_string()),
        target: PixelRect { x: 900.0, y: 100.0, width: 40.0, height: 40.0 },
        caution_level: None,
        suggested_actions: Vec::new(),
    }));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Indication { .. }));

    // Verify
    assert_eq!(mocks.speech_synthesizer.spoken_texts(), Vec::<String>::new());
}

#[test]
fn a_click_anywhere_ends_an_indication() {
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
        detail: Some("Il pulsante per salvare il file.".to_string()),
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
    click_at(&mut ai_support_session, &mocks.pointer_observer, PixelPoint { x: 300.0, y: 500.0 });

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Idle);
}

#[test]
fn a_click_on_the_panel_keeps_the_indication() {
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
        detail: Some("Il pulsante per salvare il file.".to_string()),
        target: PixelRect { x: 900.0, y: 100.0, width: 40.0, height: 40.0 },
        caution_level: None,
        suggested_actions: Vec::new(),
    }));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Indication { .. }));
    ai_support_session.handle(Command::SetPanelArea(PixelRect { x: 700.0, y: 200.0, width: 500.0, height: 212.0 }));

    // Exercise
    click_at(&mut ai_support_session, &mocks.pointer_observer, PixelPoint { x: 800.0, y: 300.0 });

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::Indication { .. }));
}

#[test]
fn a_press_on_the_panel_released_after_the_panel_moved_away_keeps_the_indication() {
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
        detail: Some("Il pulsante per salvare il file.".to_string()),
        target: PixelRect { x: 900.0, y: 100.0, width: 40.0, height: 40.0 },
        caution_level: None,
        suggested_actions: Vec::new(),
    }));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Indication { .. }));
    ai_support_session.handle(Command::SetPanelArea(PixelRect { x: 700.0, y: 200.0, width: 500.0, height: 212.0 }));

    // Exercise
    let on_the_panel = PixelPoint { x: 800.0, y: 300.0 };
    for primary_button_down in [false, true] {
        mocks.pointer_observer.set(PointerSnapshot {
            position: on_the_panel,
            primary_button_down,
            other_button_down: false,
            press_counts: None,
        });
        ai_support_session.advance();
    }
    ai_support_session.handle(Command::SetPanelArea(PixelRect { x: 1600.0, y: 1100.0, width: 500.0, height: 212.0 }));
    mocks.pointer_observer.set(PointerSnapshot {
        position: on_the_panel,
        primary_button_down: false,
        other_button_down: false,
        press_counts: None,
    });
    ai_support_session.advance();

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::Indication { .. }));
}

#[test]
fn repeat_speaks_the_indication_again() {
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
        detail: Some("Il pulsante per salvare il file.".to_string()),
        target: PixelRect { x: 900.0, y: 100.0, width: 40.0, height: 40.0 },
        caution_level: None,
        suggested_actions: Vec::new(),
    }));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Indication { .. }));
    ai_support_session.handle(Command::ShowIndicationPage {
        detail_page: Some("Il pulsante per salvare il file.".to_string()),
        page_index: 0,
        page_count: 1,
    });

    // Exercise
    ai_support_session.handle(Command::Repeat);

    // Verify
    assert_eq!(
        mocks.speech_synthesizer.spoken_texts(),
        vec![
            "È questo qui. Il pulsante per salvare il file.".to_string(),
            "È questo qui. Il pulsante per salvare il file.".to_string(),
        ]
    );
}

#[test]
fn close_ends_an_indication() {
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
    ai_support_session.handle(Command::Close);

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Idle);
}

#[test]
fn an_indication_with_suggested_actions_ends_by_reading_their_labels_as_a_question() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Questa email è vera?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Indication(Indication {
        text: "Non pagare e non rispondere".to_string(),
        detail: Some("La polizia non manda multe per email.".to_string()),
        target: PixelRect { x: 40.0, y: 80.0, width: 640.0, height: 560.0 },
        caution_level: Some(CautionLevel::Scam),
        suggested_actions: vec![
            SuggestedAction {
                label: "Mostrami come eliminarla".to_string(),
                request: Request::parse("Voglio eliminare questa email").unwrap(),
                first_step: None,
            },
            SuggestedAction {
                label: "Come la segnalo?".to_string(),
                request: Request::parse("Come segnalo questa email?").unwrap(),
                first_step: None,
            },
        ],
    }));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Indication { .. }));
    ai_support_session.handle(Command::ShowIndicationPage {
        detail_page: Some("La polizia non manda multe per email.".to_string()),
        page_index: 0,
        page_count: 1,
    });

    // Verify
    assert_eq!(
        mocks.speech_synthesizer.spoken_texts(),
        vec![
            "Non pagare e non rispondere. La polizia non manda multe per email. \
             Mostrami come eliminarla, o Come la segnalo?"
                .to_string()
        ]
    );
}

#[test]
fn an_indication_with_a_caution_but_no_detail_speaks_a_warning_before_its_text() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Questa email è vera?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Indication(Indication {
        text: "Non pagare e non rispondere".to_string(),
        detail: None,
        target: PixelRect { x: 40.0, y: 80.0, width: 640.0, height: 560.0 },
        caution_level: Some(CautionLevel::Scam),
        suggested_actions: Vec::new(),
    }));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Indication { .. }));
    ai_support_session.handle(Command::ShowIndicationPage { detail_page: None, page_index: 0, page_count: 1 });

    // Verify
    assert_eq!(mocks.speech_synthesizer.spoken_texts(), vec!["Attenzione. Non pagare e non rispondere.".to_string()]);
}

#[test]
fn an_indication_with_one_suggested_action_ends_by_reading_its_label_as_a_question() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Cosa vuol dire questo messaggio?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Indication(Indication {
        text: "Non trova la stampante".to_string(),
        detail: Some("Forse è spenta.".to_string()),
        target: PixelRect { x: 150.0, y: 140.0, width: 480.0, height: 260.0 },
        caution_level: None,
        suggested_actions: vec![SuggestedAction {
            label: "Aiutami a ricollegarla".to_string(),
            request: Request::parse("Voglio far funzionare la stampante").unwrap(),
            first_step: None,
        }],
    }));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Indication { .. }));
    ai_support_session.handle(Command::ShowIndicationPage {
        detail_page: Some("Forse è spenta.".to_string()),
        page_index: 0,
        page_count: 1,
    });

    // Verify
    assert_eq!(
        mocks.speech_synthesizer.spoken_texts(),
        vec!["Non trova la stampante. Forse è spenta. Aiutami a ricollegarla?".to_string()]
    );
}

#[test]
fn accepting_a_suggested_action_looks_at_the_screen_for_its_request() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Questa email è vera?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Indication(Indication {
        text: "Non pagare e non rispondere".to_string(),
        detail: Some("La polizia non manda multe per email.".to_string()),
        target: PixelRect { x: 40.0, y: 80.0, width: 640.0, height: 560.0 },
        caution_level: Some(CautionLevel::Scam),
        suggested_actions: vec![
            SuggestedAction {
                label: "Mostrami come eliminarla".to_string(),
                request: Request::parse("Voglio eliminare questa email").unwrap(),
                first_step: None,
            },
            SuggestedAction {
                label: "Come la segnalo?".to_string(),
                request: Request::parse("Come segnalo questa email?").unwrap(),
                first_step: None,
            },
        ],
    }));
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
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Indication { .. }));

    // Exercise
    ai_support_session.handle(Command::AcceptSuggestedAction { index: 0 });
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Looking { .. }));

    // Verify
    assert_eq!(
        ai_support_session.state().phase,
        Phase::Looking { request: Request::parse("Voglio eliminare questa email").unwrap(), told_to_wait: false }
    );
}

#[test]
fn accepting_the_second_suggested_action_asks_the_same_conversation_with_its_request() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Questa email è vera?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Indication(Indication {
        text: "Non pagare e non rispondere".to_string(),
        detail: Some("La polizia non manda multe per email.".to_string()),
        target: PixelRect { x: 40.0, y: 80.0, width: 640.0, height: 560.0 },
        caution_level: Some(CautionLevel::Scam),
        suggested_actions: vec![
            SuggestedAction {
                label: "Mostrami come eliminarla".to_string(),
                request: Request::parse("Voglio eliminare questa email").unwrap(),
                first_step: None,
            },
            SuggestedAction {
                label: "Come la segnalo?".to_string(),
                request: Request::parse("Come segnalo questa email?").unwrap(),
                first_step: None,
            },
        ],
    }));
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
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Indication { .. }));

    // Exercise
    ai_support_session.handle(Command::AcceptSuggestedAction { index: 1 });
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::CannotHelp));

    // Verify
    let conversations = mocks.guidance_model.conversations();
    assert_eq!(conversations.len(), 1);
    assert_eq!(
        conversations[0][1].reason,
        QueryReason::SuggestedActionAccepted(Request::parse("Come segnalo questa email?").unwrap())
    );
}

#[test]
fn accepting_a_suggested_action_that_the_indication_lacks_keeps_the_indication() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Questa email è vera?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Indication(Indication {
        text: "Non pagare e non rispondere".to_string(),
        detail: Some("La polizia non manda multe per email.".to_string()),
        target: PixelRect { x: 40.0, y: 80.0, width: 640.0, height: 560.0 },
        caution_level: Some(CautionLevel::Scam),
        suggested_actions: vec![SuggestedAction {
            label: "Mostrami come eliminarla".to_string(),
            request: Request::parse("Voglio eliminare questa email").unwrap(),
            first_step: None,
        }],
    }));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Indication { .. }));

    // Exercise
    ai_support_session.handle(Command::AcceptSuggestedAction { index: 1 });

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::Indication { .. }));
}

#[test]
fn the_shortcut_during_an_indication_listens_for_a_follow_up() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Cosa vuol dire questo messaggio?");
    mocks.speech_recognizer.push_text("E come la accendo?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Indication(Indication {
        text: "Non trova la stampante".to_string(),
        detail: Some("Forse è spenta.".to_string()),
        target: PixelRect { x: 150.0, y: 140.0, width: 480.0, height: 260.0 },
        caution_level: None,
        suggested_actions: Vec::new(),
    }));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Indication { .. }));

    // Exercise
    ai_support_session.handle(Command::StartAiSupportSession);

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::Listening { .. }));
}

#[test]
fn a_follow_up_goes_to_the_same_conversation_as_a_follow_up() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Cosa vuol dire questo messaggio?");
    mocks.speech_recognizer.push_text("E come la accendo?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Indication(Indication {
        text: "Non trova la stampante".to_string(),
        detail: Some("Forse è spenta.".to_string()),
        target: PixelRect { x: 150.0, y: 140.0, width: 480.0, height: 260.0 },
        caution_level: None,
        suggested_actions: Vec::new(),
    }));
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
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Indication { .. }));

    // Exercise
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::CannotHelp));

    // Verify
    let conversations = mocks.guidance_model.conversations();
    assert_eq!(conversations.len(), 1);
    assert_eq!(conversations[0][1].reason, QueryReason::FollowUp(Request::parse("E come la accendo?").unwrap()));
}

#[test]
fn a_follow_up_takes_a_new_screenshot() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Cosa vuol dire questo messaggio?");
    mocks.speech_recognizer.push_text("E come la accendo?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Indication(Indication {
        text: "Non trova la stampante".to_string(),
        detail: Some("Forse è spenta.".to_string()),
        target: PixelRect { x: 150.0, y: 140.0, width: 480.0, height: 260.0 },
        caution_level: None,
        suggested_actions: Vec::new(),
    }));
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
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Indication { .. }));

    // Exercise
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::CannotHelp));

    // Verify
    assert_eq!(mocks.screen_capturer.captures_taken(), 2);
}

#[test]
fn a_follow_up_shows_the_new_question_while_looking() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Cosa vuol dire questo messaggio?");
    mocks.speech_recognizer.push_text("E come la accendo?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Indication(Indication {
        text: "Non trova la stampante".to_string(),
        detail: Some("Forse è spenta.".to_string()),
        target: PixelRect { x: 150.0, y: 140.0, width: 480.0, height: 260.0 },
        caution_level: None,
        suggested_actions: Vec::new(),
    }));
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
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Indication { .. }));

    // Exercise
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Looking { .. }));

    // Verify
    assert_eq!(
        ai_support_session.state().phase,
        Phase::Looking { request: Request::parse("E come la accendo?").unwrap(), told_to_wait: false }
    );
}

#[test]
fn a_follow_up_heard_after_not_hearing_it_goes_as_a_follow_up() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Cosa vuol dire questo messaggio?");
    mocks.speech_recognizer.push_text(" ");
    mocks.speech_recognizer.push_text("E come la accendo?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Indication(Indication {
        text: "Non trova la stampante".to_string(),
        detail: Some("Forse è spenta.".to_string()),
        target: PixelRect { x: 150.0, y: 140.0, width: 480.0, height: 260.0 },
        caution_level: None,
        suggested_actions: Vec::new(),
    }));
    mocks.guidance_model.push_guidance(Guidance::CannotHelp);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Indication { .. }));
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::NotHeard));

    // Exercise
    ai_support_session.handle(Command::Retry);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::CannotHelp));

    // Verify
    let queries = mocks.guidance_model.guidance_queries();
    assert_eq!(queries[1].reason, QueryReason::FollowUp(Request::parse("E come la accendo?").unwrap()));
}

#[test]
fn retrying_a_follow_up_whose_look_failed_asks_it_again_as_a_follow_up() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Cosa vuol dire questo messaggio?");
    mocks.speech_recognizer.push_text("E come la accendo?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Indication(Indication {
        text: "Non trova la stampante".to_string(),
        detail: Some("Forse è spenta.".to_string()),
        target: PixelRect { x: 150.0, y: 140.0, width: 480.0, height: 260.0 },
        caution_level: None,
        suggested_actions: Vec::new(),
    }));
    mocks.guidance_model.push_failure(RequirementError::new("no network"));
    mocks.guidance_model.push_guidance(Guidance::CannotHelp);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Indication { .. }));
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Problem { .. }));

    // Exercise
    ai_support_session.handle(Command::Retry);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::CannotHelp));

    // Verify
    let queries = mocks.guidance_model.guidance_queries();
    assert_eq!(
        queries.last().map(|query| query.reason.clone()),
        Some(QueryReason::FollowUp(Request::parse("E come la accendo?").unwrap()))
    );
}

#[test]
fn showing_the_first_page_of_a_long_indication_reads_its_text_and_that_page_only() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Questa email è vera?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Indication(Indication {
        text: "Non pagare e non rispondere".to_string(),
        detail: Some("La polizia non manda multe per email. Chi la manda vuole i tuoi dati.".to_string()),
        target: PixelRect { x: 40.0, y: 80.0, width: 640.0, height: 560.0 },
        caution_level: Some(CautionLevel::Scam),
        suggested_actions: vec![SuggestedAction {
            label: "Mostrami come eliminarla".to_string(),
            request: Request::parse("Voglio eliminare questa email").unwrap(),
            first_step: None,
        }],
    }));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Indication { .. }));

    // Exercise
    ai_support_session.handle(Command::ShowIndicationPage {
        detail_page: Some("La polizia non manda multe per email.".to_string()),
        page_index: 0,
        page_count: 2,
    });

    // Verify
    assert_eq!(
        mocks.speech_synthesizer.spoken_texts().last(),
        Some(&"Non pagare e non rispondere. La polizia non manda multe per email.".to_string())
    );
}

#[test]
fn showing_the_last_page_of_a_long_indication_reads_that_page_and_its_suggested_actions_question() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Questa email è vera?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Indication(Indication {
        text: "Non pagare e non rispondere".to_string(),
        detail: Some("La polizia non manda multe per email. Chi la manda vuole i tuoi dati.".to_string()),
        target: PixelRect { x: 40.0, y: 80.0, width: 640.0, height: 560.0 },
        caution_level: Some(CautionLevel::Scam),
        suggested_actions: vec![SuggestedAction {
            label: "Mostrami come eliminarla".to_string(),
            request: Request::parse("Voglio eliminare questa email").unwrap(),
            first_step: None,
        }],
    }));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Indication { .. }));

    // Exercise
    ai_support_session.handle(Command::ShowIndicationPage {
        detail_page: Some("Chi la manda vuole i tuoi dati.".to_string()),
        page_index: 1,
        page_count: 2,
    });

    // Verify
    assert_eq!(
        mocks.speech_synthesizer.spoken_texts().last(),
        Some(&"Chi la manda vuole i tuoi dati. Mostrami come eliminarla?".to_string())
    );
}

#[test]
fn repeat_on_a_page_of_a_long_indication_reads_that_page_again() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Questa email è vera?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Indication(Indication {
        text: "Non pagare e non rispondere".to_string(),
        detail: Some("La polizia non manda multe per email. Chi la manda vuole i tuoi dati.".to_string()),
        target: PixelRect { x: 40.0, y: 80.0, width: 640.0, height: 560.0 },
        caution_level: Some(CautionLevel::Scam),
        suggested_actions: vec![SuggestedAction {
            label: "Mostrami come eliminarla".to_string(),
            request: Request::parse("Voglio eliminare questa email").unwrap(),
            first_step: None,
        }],
    }));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Indication { .. }));
    ai_support_session.handle(Command::ShowIndicationPage {
        detail_page: Some("La polizia non manda multe per email.".to_string()),
        page_index: 0,
        page_count: 2,
    });

    // Exercise
    ai_support_session.handle(Command::Repeat);

    // Verify
    assert_eq!(
        mocks.speech_synthesizer.spoken_texts(),
        vec![
            "Non pagare e non rispondere. La polizia non manda multe per email.".to_string(),
            "Non pagare e non rispondere. La polizia non manda multe per email.".to_string(),
        ]
    );
}

#[test]
fn without_a_pointer_observer_a_click_anywhere_keeps_the_indication() {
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
        detail: Some("Il pulsante per salvare il file.".to_string()),
        target: PixelRect { x: 900.0, y: 100.0, width: 40.0, height: 40.0 },
        caution_level: None,
        suggested_actions: Vec::new(),
    }));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session_without_pointer_observer(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Indication { .. }));

    // Exercise
    click_at(&mut ai_support_session, &mocks.pointer_observer, PixelPoint { x: 300.0, y: 500.0 });
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(60));

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::Indication { .. }));
}

#[test]
fn without_a_pointer_observer_close_ends_the_indication() {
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
        detail: Some("Il pulsante per salvare il file.".to_string()),
        target: PixelRect { x: 900.0, y: 100.0, width: 40.0, height: 40.0 },
        caution_level: None,
        suggested_actions: Vec::new(),
    }));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session_without_pointer_observer(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Indication { .. }));

    // Exercise
    ai_support_session.handle(Command::Close);

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Idle);
}

#[test]
fn accepting_a_suggested_action_with_its_first_step_shows_the_step_without_looking_again() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Questa email è vera?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Indication(Indication {
        text: "Non pagare e non rispondere".to_string(),
        detail: Some("La polizia non manda multe per email.".to_string()),
        target: PixelRect { x: 40.0, y: 80.0, width: 640.0, height: 560.0 },
        caution_level: Some(CautionLevel::Scam),
        suggested_actions: vec![SuggestedAction {
            label: "Eliminala".to_string(),
            request: Request::parse("Voglio eliminare questa email").unwrap(),
            first_step: Some(ClickStep {
                instruction: "Clicca su «Elimina»".to_string(),
                detail: None,
                target: PixelRect { x: 700.0, y: 20.0, width: 80.0, height: 30.0 },
                recovery: false,
                completes_request: true,
                caution_level: None,
            }),
        }],
    }));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Indication { .. }));

    // Exercise
    ai_support_session.handle(Command::AcceptSuggestedAction { index: 0 });

    // Verify
    assert!(matches!(
        ai_support_session.state().phase,
        Phase::ClickStep { number: 1, ref step, .. } if step.instruction == "Clicca su «Elimina»"
    ));
    assert_eq!(mocks.guidance_model.guidance_queries().len(), 1);
}

#[test]
fn a_click_on_the_first_step_of_an_accepted_action_is_asked_about_with_the_action() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Questa email è vera?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Indication(Indication {
        text: "Non pagare e non rispondere".to_string(),
        detail: Some("La polizia non manda multe per email.".to_string()),
        target: PixelRect { x: 40.0, y: 80.0, width: 640.0, height: 560.0 },
        caution_level: Some(CautionLevel::Scam),
        suggested_actions: vec![SuggestedAction {
            label: "Eliminala".to_string(),
            request: Request::parse("Voglio eliminare questa email").unwrap(),
            first_step: Some(ClickStep {
                instruction: "Clicca su «Elimina»".to_string(),
                detail: None,
                target: PixelRect { x: 700.0, y: 20.0, width: 80.0, height: 30.0 },
                recovery: false,
                completes_request: false,
                caution_level: None,
            }),
        }],
    }));
    mocks.guidance_model.push_guidance(Guidance::CannotHelp);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Indication { .. }));
    ai_support_session.handle(Command::AcceptSuggestedAction { index: 0 });

    // Exercise
    click_at(&mut ai_support_session, &mocks.pointer_observer, PixelPoint { x: 740.0, y: 35.0 });
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::CannotHelp));

    // Verify
    assert_eq!(
        mocks.guidance_model.guidance_queries()[1].reason,
        QueryReason::SuggestedActionStepOutcome {
            request: Request::parse("Voglio eliminare questa email").unwrap(),
            outcome: StepOutcome::ClickedInsideTarget,
        }
    );
}

#[test]
fn accepting_a_suggested_action_with_its_first_step_looks_again_where_clicks_cannot_be_seen() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Questa email è vera?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Indication(Indication {
        text: "Non pagare e non rispondere".to_string(),
        detail: Some("La polizia non manda multe per email.".to_string()),
        target: PixelRect { x: 40.0, y: 80.0, width: 640.0, height: 560.0 },
        caution_level: Some(CautionLevel::Scam),
        suggested_actions: vec![SuggestedAction {
            label: "Eliminala".to_string(),
            request: Request::parse("Voglio eliminare questa email").unwrap(),
            first_step: Some(ClickStep {
                instruction: "Clicca su «Elimina»".to_string(),
                detail: None,
                target: PixelRect { x: 700.0, y: 20.0, width: 80.0, height: 30.0 },
                recovery: false,
                completes_request: true,
                caution_level: None,
            }),
        }],
    }));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session_without_pointer_observer(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Indication { .. }));

    // Exercise
    ai_support_session.handle(Command::AcceptSuggestedAction { index: 0 });
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Looking { .. }));

    // Verify
    assert_eq!(
        ai_support_session.state().phase,
        Phase::Looking { request: Request::parse("Voglio eliminare questa email").unwrap(), told_to_wait: false }
    );
}

#[test]
fn accepting_a_suggested_action_after_a_key_pressed_on_its_screen_looks_again() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Questa email è vera?");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Indication(Indication {
        text: "Non pagare e non rispondere".to_string(),
        detail: Some("La polizia non manda multe per email.".to_string()),
        target: PixelRect { x: 40.0, y: 80.0, width: 640.0, height: 560.0 },
        caution_level: Some(CautionLevel::Scam),
        suggested_actions: vec![SuggestedAction {
            label: "Eliminala".to_string(),
            request: Request::parse("Voglio eliminare questa email").unwrap(),
            first_step: Some(ClickStep {
                instruction: "Clicca su «Elimina»".to_string(),
                detail: None,
                target: PixelRect { x: 700.0, y: 20.0, width: 80.0, height: 30.0 },
                recovery: false,
                completes_request: true,
                caution_level: None,
            }),
        }],
    }));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Indication { .. }));
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(100));

    // Exercise
    mocks.key_observer.set_since_last_key_press(Some(Duration::ZERO));
    ai_support_session.handle(Command::AcceptSuggestedAction { index: 0 });
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Looking { .. }));

    // Verify
    assert_eq!(
        ai_support_session.state().phase,
        Phase::Looking { request: Request::parse("Voglio eliminare questa email").unwrap(), told_to_wait: false }
    );
}

#[test]
fn pointer_polls_that_keep_failing_keep_the_indication_until_close() {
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
        detail: Some("Il pulsante per salvare il file.".to_string()),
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
    mocks.pointer_observer.fail();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(5));

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::Indication { .. }));
}
