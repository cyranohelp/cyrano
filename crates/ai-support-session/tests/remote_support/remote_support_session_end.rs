use std::time::Duration;

use crate::common::{Mocks, advance_for};
use cyrano_ai_support_session::{
    Command, Helper, HelperVoice, Language, Phase, RemoteSupportSessionPhase, RemoteSupportSessionState, SoundEffect,
};

#[test]
fn ending_shows_that_the_remote_support_session_ended() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(1));
    ai_support_session.handle(Command::AnswerHelperCall);
    mocks.helper_call_receiver.set_remote_support_session_state(RemoteSupportSessionState::Connected {
        pointer: None,
        helper_voice: HelperVoice { microphone_on: true, level: 0.0 },
    });
    ai_support_session.advance();

    // Exercise
    ai_support_session.handle(Command::EndRemoteSupportSession);

    // Verify
    assert!(matches!(
        ai_support_session.state().phase,
        Phase::RemoteSupportSession { remote_support_session_phase: RemoteSupportSessionPhase::Ended, .. }
    ));
}

#[test]
fn ending_ends_the_remote_support_session() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(1));
    ai_support_session.handle(Command::AnswerHelperCall);
    mocks.helper_call_receiver.set_remote_support_session_state(RemoteSupportSessionState::Connected {
        pointer: None,
        helper_voice: HelperVoice { microphone_on: true, level: 0.0 },
    });
    ai_support_session.advance();

    // Exercise
    ai_support_session.handle(Command::EndRemoteSupportSession);

    // Verify
    assert_eq!(mocks.helper_call_receiver.dropped_remote_support_sessions(), 1);
}

#[test]
fn a_remote_support_session_that_the_helper_ends_shows_that_it_ended() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(1));
    ai_support_session.handle(Command::AnswerHelperCall);
    mocks.helper_call_receiver.set_remote_support_session_state(RemoteSupportSessionState::Connected {
        pointer: None,
        helper_voice: HelperVoice { microphone_on: true, level: 0.0 },
    });
    ai_support_session.advance();

    // Exercise
    mocks.helper_call_receiver.set_remote_support_session_state(RemoteSupportSessionState::Ended);
    ai_support_session.advance();

    // Verify
    assert!(matches!(
        ai_support_session.state().phase,
        Phase::RemoteSupportSession { remote_support_session_phase: RemoteSupportSessionPhase::Ended, .. }
    ));
}

#[test]
fn the_end_of_a_remote_support_session_closes_by_itself_after_two_seconds() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(1));
    ai_support_session.handle(Command::AnswerHelperCall);
    mocks.helper_call_receiver.set_remote_support_session_state(RemoteSupportSessionState::Connected {
        pointer: None,
        helper_voice: HelperVoice { microphone_on: true, level: 0.0 },
    });
    ai_support_session.advance();
    ai_support_session.handle(Command::EndRemoteSupportSession);

    // Exercise
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(2));

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Idle);
}

#[test]
fn closing_the_end_of_a_remote_support_session_returns_to_idle() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(1));
    ai_support_session.handle(Command::AnswerHelperCall);
    mocks.helper_call_receiver.set_remote_support_session_state(RemoteSupportSessionState::Ended);
    ai_support_session.advance();

    // Exercise
    ai_support_session.handle(Command::Close);

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Idle);
}

#[test]
fn a_remote_support_session_that_cannot_connect_shows_that_it_did_not_connect() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(1));
    ai_support_session.handle(Command::AnswerHelperCall);

    // Exercise
    mocks.helper_call_receiver.set_remote_support_session_state(RemoteSupportSessionState::NotConnected);
    ai_support_session.advance();

    // Verify
    assert!(matches!(
        ai_support_session.state().phase,
        Phase::RemoteSupportSession { remote_support_session_phase: RemoteSupportSessionPhase::NotConnected, .. }
    ));
}

#[test]
fn a_remote_support_session_that_is_over_is_dropped() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(1));
    ai_support_session.handle(Command::AnswerHelperCall);

    // Exercise
    mocks.helper_call_receiver.set_remote_support_session_state(RemoteSupportSessionState::NotConnected);
    ai_support_session.advance();

    // Verify
    assert_eq!(mocks.helper_call_receiver.dropped_remote_support_sessions(), 1);
}

#[test]
fn closing_after_a_remote_support_session_did_not_connect_returns_to_idle() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(1));
    ai_support_session.handle(Command::AnswerHelperCall);
    mocks.helper_call_receiver.set_remote_support_session_state(RemoteSupportSessionState::NotConnected);
    ai_support_session.advance();

    // Exercise
    ai_support_session.handle(Command::Close);

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Idle);
}

#[test]
fn closing_during_a_connected_remote_support_session_keeps_it() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(1));
    ai_support_session.handle(Command::AnswerHelperCall);
    mocks.helper_call_receiver.set_remote_support_session_state(RemoteSupportSessionState::Connected {
        pointer: None,
        helper_voice: HelperVoice { microphone_on: true, level: 0.0 },
    });
    ai_support_session.advance();

    // Exercise
    ai_support_session.handle(Command::Close);

    // Verify
    assert!(matches!(
        ai_support_session.state().phase,
        Phase::RemoteSupportSession { remote_support_session_phase: RemoteSupportSessionPhase::Connected { .. }, .. }
    ));
}

#[test]
fn ending_a_remote_support_session_that_connected_rings_the_falling_bell() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(1));
    ai_support_session.handle(Command::AnswerHelperCall);
    mocks.helper_call_receiver.set_remote_support_session_state(RemoteSupportSessionState::Connected {
        pointer: None,
        helper_voice: HelperVoice { microphone_on: true, level: 0.0 },
    });
    ai_support_session.advance();

    // Exercise
    ai_support_session.handle(Command::EndRemoteSupportSession);

    // Verify
    assert!(
        mocks
            .sound_effect_player
            .played_sound_effects()
            .ends_with(&[SoundEffect::BellRising, SoundEffect::BellFalling])
    );
}

#[test]
fn a_remote_support_session_that_the_helper_ends_rings_the_falling_bell() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(1));
    ai_support_session.handle(Command::AnswerHelperCall);
    mocks.helper_call_receiver.set_remote_support_session_state(RemoteSupportSessionState::Connected {
        pointer: None,
        helper_voice: HelperVoice { microphone_on: true, level: 0.0 },
    });
    ai_support_session.advance();

    // Exercise
    mocks.helper_call_receiver.set_remote_support_session_state(RemoteSupportSessionState::Ended);
    ai_support_session.advance();

    // Verify
    assert!(
        mocks
            .sound_effect_player
            .played_sound_effects()
            .ends_with(&[SoundEffect::BellRising, SoundEffect::BellFalling])
    );
}

#[test]
fn ending_a_remote_support_session_before_it_connects_rings_no_bell() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(1));
    ai_support_session.handle(Command::AnswerHelperCall);

    // Exercise
    ai_support_session.handle(Command::EndRemoteSupportSession);

    // Verify
    assert!(
        !mocks
            .sound_effect_player
            .played_sound_effects()
            .iter()
            .any(|sound_effect| matches!(sound_effect, SoundEffect::BellRising | SoundEffect::BellFalling))
    );
}

#[test]
fn a_remote_support_session_that_could_not_connect_rings_no_bell() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(1));
    ai_support_session.handle(Command::AnswerHelperCall);

    // Exercise
    mocks.helper_call_receiver.set_remote_support_session_state(RemoteSupportSessionState::NotConnected);
    ai_support_session.advance();

    // Verify
    assert!(
        !mocks
            .sound_effect_player
            .played_sound_effects()
            .iter()
            .any(|sound_effect| matches!(sound_effect, SoundEffect::BellRising | SoundEffect::BellFalling))
    );
}
