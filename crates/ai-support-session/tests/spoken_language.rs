mod common;

use std::time::Duration;

use common::{Mocks, advance_for, advance_until};
use cyrano_ai_support_session::{
    ClickStep, Command, Guidance, Language, ManualStep, Phase, PixelRect, Screenshot, Step,
};

#[test]
fn the_first_query_of_an_ai_support_session_asks_for_the_desktop_apps_language() {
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
    let mut ai_support_session = mocks.ai_support_session(Language::English, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(300));

    // Verify
    let guidance_queries = mocks.guidance_model.guidance_queries();
    assert_eq!(
        guidance_queries.iter().map(|guidance_query| guidance_query.language).collect::<Vec<_>>(),
        vec![Language::English]
    );
}

#[test]
fn after_guidance_written_in_another_language_the_next_query_asks_for_that_language() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    for _ in 0..2 {
        mocks.screen_capturer.push_screenshot(Screenshot {
            width: 4,
            height: 4,
            rgba: vec![0; 64].into(),
            scale_factor: 1.0,
        });
    }
    mocks.guidance_model.push_guidance_in(Language::Italian, Guidance::Wait);
    mocks.guidance_model.push_guidance(Guidance::CannotHelp);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::English, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::CannotHelp));

    // Verify
    let guidance_queries = mocks.guidance_model.guidance_queries();
    assert_eq!(
        guidance_queries.iter().map(|guidance_query| guidance_query.language).collect::<Vec<_>>(),
        vec![Language::English, Language::Italian]
    );
}

#[test]
fn a_step_written_in_another_language_is_read_aloud_in_that_language() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance_in(
        Language::Italian,
        Guidance::Step(Step::Click(ClickStep {
            instruction: "Fai doppio clic qui".to_string(),
            detail: None,
            target: PixelRect { x: 28.0, y: 484.0, width: 200.0, height: 184.0 },
            recovery: false,
            completes_request: false,
            caution_level: None,
        })),
    );

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::English, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(300));

    // Verify
    assert_eq!(mocks.speech_synthesizer.spoken_languages(), vec![Language::Italian]);
}

#[test]
fn a_manual_step_written_in_english_for_an_italian_desktop_app_names_the_next_button_as_the_panel_shows_it() {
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
        Guidance::Step(Step::Manual(ManualStep {
            instruction: "Put the sheet in the scanner, face down".to_string(),
            detail: None,
            recovery: false,
            completes_request: false,
            caution_level: None,
        })),
    );

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(300));

    // Verify
    assert_eq!(
        mocks.speech_synthesizer.spoken_texts(),
        vec!["Put the sheet in the scanner, face down. When you're done, press Avanti.".to_string()]
    );
}

#[test]
fn guidance_written_in_italian_for_an_english_desktop_app_is_announced_done_in_italian() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance_in(
        Language::Italian,
        Guidance::Done { message: Some("La scansione è pronta.".to_string()), announce: true },
    );

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::English, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(300));

    // Verify
    assert_eq!(mocks.speech_synthesizer.spoken_texts(), vec!["Fatto! La scansione è pronta.".to_string()]);
}

#[test]
fn the_ai_support_session_after_one_guided_in_another_language_says_in_the_desktop_apps_language_that_it_did_not_hear()
{
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Voglio scansionare un documento");
    mocks.speech_recognizer.push_text("");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance_in(Language::Italian, Guidance::Done { message: None, announce: false });

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::English, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(300));
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    ai_support_session.advance();

    // Verify
    assert_eq!(
        mocks.speech_synthesizer.spoken_texts(),
        vec!["I didn't catch that. Let's try again: speak slowly, close to the computer.".to_string()]
    );
}
