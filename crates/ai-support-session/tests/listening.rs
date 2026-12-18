mod common;

use std::time::Duration;

use common::{Mocks, advance_for, advance_until};
use cyrano_ai_support_session::{
    Command, Language, Phase, Problem, Request, RequirementError, Screenshot, SoundEffect,
};

#[test]
fn starting_an_ai_support_session_starts_listening() {
    // Setup SUT
    let mocks = Mocks::new();
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");

    // Exercise
    ai_support_session.handle(Command::StartAiSupportSession);

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::Listening { .. }));
    assert_eq!(mocks.microphone.recordings_started(), 1);
}

#[test]
fn starting_to_listen_stops_the_desktop_apps_voice() {
    // Setup SUT
    let mocks = Mocks::new();
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");

    // Exercise
    ai_support_session.handle(Command::StartAiSupportSession);

    // Verify
    assert_eq!(mocks.speech_synthesizer.stops(), 1);
}

#[test]
fn listening_shows_the_latest_microphone_levels() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.microphone.set_levels(vec![0.1, 0.4, 0.2]);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(30));

    // Verify
    assert_eq!(
        ai_support_session.state().phase,
        Phase::Listening { levels: vec![0.1, 0.4, 0.2], transcript: String::new() }
    );
}

#[test]
fn listening_shows_at_most_twenty_levels() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.microphone.set_levels((1..=25).map(|level| level as f32 / 100.0).collect());

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(250));

    // Verify
    let Phase::Listening { levels, .. } = ai_support_session.state().phase else {
        panic!("the AI support session stopped listening");
    };
    assert_eq!(levels, (6..=25).map(|level| level as f32 / 100.0).collect::<Vec<f32>>());
}

#[test]
fn a_long_silence_keeps_listening() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.microphone.set_levels(vec![0.0; 2000]);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(10));

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::Listening { .. }));
}

#[test]
fn thirty_seconds_end_listening_and_recognize_the_speech() {
    // Setup SUT
    let mocks = Mocks::new();
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(30));

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Transcribing);
}

#[test]
fn finishing_speaking_ends_listening_and_recognizes_the_speech() {
    // Setup SUT
    let mocks = Mocks::new();
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Transcribing);
}

#[test]
fn the_heard_request_is_shown_while_looking_at_the_screen() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text(" Voglio scansionare un documento ");
    mocks.screen_capturer.push_screenshot(Screenshot {
        width: 4,
        height: 4,
        rgba: vec![0; 64].into(),
        scale_factor: 1.0,
    });

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_until(&mut ai_support_session, &mocks.clock, |phase| matches!(phase, Phase::Looking { .. }));

    // Verify
    assert_eq!(
        ai_support_session.state().phase,
        Phase::Looking { request: Request::parse("Voglio scansionare un documento").unwrap(), told_to_wait: false }
    );
}

#[test]
fn an_empty_transcription_shows_not_heard() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("   ");

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    ai_support_session.advance();

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::NotHeard);
}

#[test]
fn not_heard_is_spoken() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("");

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    ai_support_session.advance();

    // Verify
    assert_eq!(
        mocks.speech_synthesizer.spoken_texts(),
        vec!["Non ho capito. Riproviamo: parla con calma, vicino al computer.".to_string()]
    );
}

#[test]
fn retry_after_not_heard_listens_again() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("");

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    ai_support_session.advance();

    // Exercise
    ai_support_session.handle(Command::Retry);

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::Listening { .. }));
    assert_eq!(mocks.microphone.recordings_started(), 2);
}

#[test]
fn starting_an_ai_support_session_after_not_heard_listens_again() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_text("");

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    ai_support_session.advance();

    // Exercise
    ai_support_session.handle(Command::StartAiSupportSession);

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::Listening { .. }));
    assert_eq!(mocks.microphone.recordings_started(), 2);
}

#[test]
fn a_microphone_that_cannot_record_shows_the_problem() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.microphone.fail_with("no input device");

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");

    // Exercise
    ai_support_session.handle(Command::StartAiSupportSession);

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Problem { problem: Problem::Other });
}

#[test]
fn a_speech_recognizer_failure_shows_the_problem() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_failure(RequirementError::new("network unreachable"));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    ai_support_session.advance();

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Problem { problem: Problem::Other });
}

#[test]
fn the_problem_is_spoken() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_failure(RequirementError::new("network unreachable"));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    ai_support_session.advance();

    // Verify
    assert_eq!(mocks.speech_synthesizer.spoken_texts(), vec!["C'è stato un problema. Riprova tra poco.".to_string()]);
}

#[test]
fn retry_after_a_speech_recognizer_failure_listens_again() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_failure(RequirementError::new("network unreachable"));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    ai_support_session.advance();

    // Exercise
    ai_support_session.handle(Command::Retry);

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::Listening { .. }));
}

#[test]
fn close_after_a_problem_returns_to_idle() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_failure(RequirementError::new("network unreachable"));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);
    ai_support_session.advance();

    // Exercise
    ai_support_session.handle(Command::Close);

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Idle);
}

#[test]
fn starting_an_ai_support_session_plays_the_knocks() {
    // Setup SUT
    let mocks = Mocks::new();
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");

    // Exercise
    ai_support_session.handle(Command::StartAiSupportSession);

    // Verify
    assert_eq!(mocks.sound_effect_player.played_sound_effects(), vec![SoundEffect::Knocks]);
}

#[test]
fn while_the_knocks_play_the_listening_phase_shows() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.sound_effect_player.set_duration(Some(Duration::from_millis(420)));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");

    // Exercise
    ai_support_session.handle(Command::StartAiSupportSession);

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Listening { levels: Vec::new(), transcript: String::new() });
}

#[test]
fn while_the_knocks_play_the_microphone_stays_closed() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.sound_effect_player.set_duration(Some(Duration::from_millis(420)));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");

    // Exercise
    ai_support_session.handle(Command::StartAiSupportSession);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(400));

    // Verify
    assert_eq!(mocks.microphone.recordings_started(), 0);
}

#[test]
fn the_microphone_opens_once_the_knocks_have_played() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.sound_effect_player.set_duration(Some(Duration::from_millis(420)));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");

    // Exercise
    ai_support_session.handle(Command::StartAiSupportSession);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(430));

    // Verify
    assert_eq!(mocks.microphone.recordings_started(), 1);
}

#[test]
fn with_the_sound_effects_off_the_microphone_opens_at_once() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.sound_effect_player.set_duration(Some(Duration::from_millis(420)));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session_without_sound_effects(Language::Italian, "");

    // Exercise
    ai_support_session.handle(Command::StartAiSupportSession);

    // Verify
    assert_eq!(mocks.microphone.recordings_started(), 1);
}

#[test]
fn where_the_knocks_cannot_play_the_microphone_opens_at_once() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.sound_effect_player.set_duration(None);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");

    // Exercise
    ai_support_session.handle(Command::StartAiSupportSession);

    // Verify
    assert_eq!(mocks.microphone.recordings_started(), 1);
}

#[test]
fn finishing_speaking_while_the_knocks_play_says_that_nothing_was_heard() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.sound_effect_player.set_duration(Some(Duration::from_millis(420)));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::NotHeard);
}

#[test]
fn finishing_speaking_while_the_knocks_play_opens_no_microphone() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.sound_effect_player.set_duration(Some(Duration::from_millis(420)));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(1));

    // Verify
    assert_eq!(mocks.microphone.recordings_started(), 0);
}

#[test]
fn cancelling_while_the_knocks_play_opens_no_microphone() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.sound_effect_player.set_duration(Some(Duration::from_millis(420)));

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    ai_support_session.handle(Command::Cancel);
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(1));

    // Verify
    assert_eq!(mocks.microphone.recordings_started(), 0);
}
