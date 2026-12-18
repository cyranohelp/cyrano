mod common;

use std::time::Duration;

use common::{Mocks, advance_for, advance_until};
use cyrano_ai_support_session::{Command, Language, Phase, Problem, Request, RequirementError, Screenshot};

#[test]
fn listening_shows_no_transcript_before_anything_is_heard() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_transcripts(&["Voglio"], "Voglio stampare");

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");

    // Exercise
    ai_support_session.handle(Command::StartAiSupportSession);

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Listening { levels: Vec::new(), transcript: String::new() });
}

#[test]
fn listening_shows_what_the_speech_recognizer_has_heard_so_far() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_transcripts(&["Voglio", "Voglio stampa", "Voglio stampare"], "Voglio stampare");

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(20));

    // Verify
    let Phase::Listening { transcript, .. } = ai_support_session.state().phase else {
        panic!("the AI support session stopped listening");
    };
    assert_eq!(transcript, "Voglio stampa");
}

#[test]
fn the_microphones_audio_goes_to_the_speech_recognizer_while_the_user_speaks() {
    // Setup SUT
    let mocks = Mocks::new();
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(10));

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::Listening { .. }));
    assert_eq!(mocks.speech_recognizer.samples_sent(), 8000);
}

#[test]
fn the_final_transcript_is_the_request_even_when_the_last_transcript_shown_differs() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_transcripts(&["Voglio stampa la"], "Voglio stampare la foto");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(10));

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Looking { .. }));

    // Verify
    assert_eq!(
        ai_support_session.state().phase,
        Phase::Looking { request: Request::parse("Voglio stampare la foto").unwrap(), told_to_wait: false }
    );
}

#[test]
fn a_final_transcript_that_hears_nothing_shows_not_heard_whatever_was_shown() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_transcripts(&["Eh"], " ");

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(10));

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    ai_support_session.advance();

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::NotHeard);
}

#[test]
fn a_transcription_that_fails_while_the_user_speaks_shows_the_problem_at_once() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_failure_while_listening(&["Voglio"], RequirementError::new("the stream was closed"));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(20));

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Problem { problem: Problem::Other });
}

#[test]
fn a_transcription_that_cannot_start_shows_the_problem_before_the_user_finishes() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_failure_while_listening(&[], RequirementError::new("the stream's URL has expired"));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(10));

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Problem { problem: Problem::Other });
}

#[test]
fn a_transcription_that_fails_while_the_user_speaks_is_spoken_as_a_problem() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_failure_while_listening(&[], RequirementError::new("the stream was closed"));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(10));

    // Verify
    assert_eq!(mocks.speech_synthesizer.spoken_texts(), vec!["C'è stato un problema. Riprova tra poco.".to_string()]);
}

#[test]
fn retry_after_a_transcription_failed_while_the_user_spoke_listens_with_a_new_transcription() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_failure_while_listening(&[], RequirementError::new("the stream was closed"));
    mocks.speech_recognizer.push_transcripts(&["Voglio"], "Voglio stampare");

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(10));

    // Exercise
    ai_support_session.handle(Command::Retry);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(10));

    // Verify
    assert_eq!(
        ai_support_session.state().phase,
        Phase::Listening { levels: vec![0.0], transcript: "Voglio".to_string() }
    );
}

#[test]
fn finishing_speaking_after_a_transcription_failed_keeps_the_problem() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_failure_while_listening(&[], RequirementError::new("the stream was closed"));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(10));

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Problem { problem: Problem::Other });
}
