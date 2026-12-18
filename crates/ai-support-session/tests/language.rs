mod common;

use std::time::Duration;

use common::{Mocks, advance_for};
use cyrano_ai_support_session::{Command, Guidance, Language, ManualStep, Screenshot, Step};

#[test]
fn an_ai_support_session_in_english_says_in_english_that_it_did_not_hear() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("");

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::English, "");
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

#[test]
fn an_ai_support_session_in_lithuanian_says_in_lithuanian_that_it_did_not_hear() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("");

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Lithuanian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    ai_support_session.advance();

    // Verify
    assert_eq!(
        mocks.speech_synthesizer.spoken_texts(),
        vec!["Nesupratau. Pabandykime dar kartą: kalbėkite ramiai, arčiau kompiuterio.".to_string()]
    );
}

#[test]
fn an_ai_support_session_in_english_announces_in_english_that_the_request_is_done() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("I want to scan a document");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks
        .guidance_model
        .push_guidance(Guidance::Done { message: Some("The scan is ready.".to_string()), announce: true });

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::English, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(300));

    // Verify
    assert_eq!(mocks.speech_synthesizer.spoken_texts(), vec!["Done! The scan is ready.".to_string()]);
}

#[test]
fn an_ai_support_session_in_lithuanian_says_in_lithuanian_to_press_next_after_a_manual_step() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Noriu nuskenuoti dokumentą");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::Step(Step::Manual(ManualStep {
        instruction: "Įrašykite dokumento pavadinimą".to_string(),
        detail: None,
        recovery: false,
        completes_request: false,
        caution_level: None,
    })));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Lithuanian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(300));

    // Verify
    assert_eq!(
        mocks.speech_synthesizer.spoken_texts(),
        vec!["Įrašykite dokumento pavadinimą. Kai baigsite, paspauskite „Toliau“.".to_string()]
    );
}

#[test]
fn an_ai_support_session_in_lithuanian_says_in_lithuanian_that_it_cannot_help() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("Noriu pervesti pinigus");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });
    mocks.guidance_model.push_guidance(Guidance::CannotHelp);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Lithuanian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(300));

    // Verify
    assert_eq!(
        mocks.speech_synthesizer.spoken_texts(),
        vec!["Čia negaliu jums padėti. Pabandykite paklausti kitaip.".to_string()]
    );
}
