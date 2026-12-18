use std::time::Duration;

use crate::common::{Mocks, advance_for, click_at};
use cyrano_ai_support_session::{
    Command, Helper, HelperVoice, Language, Phase, PixelPoint, PixelRect, RemoteSupportSessionPhase,
    RemoteSupportSessionState, SoundEffect,
};

#[test]
fn a_remote_support_session_that_connects_is_connected_with_the_microphone_on() {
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
    mocks.helper_call_receiver.set_remote_support_session_state(RemoteSupportSessionState::Connected {
        pointer: None,
        helper_voice: HelperVoice { microphone_on: true, level: 0.0 },
    });
    ai_support_session.advance();

    // Verify
    assert!(matches!(
        ai_support_session.state().phase,
        Phase::RemoteSupportSession {
            remote_support_session_phase: RemoteSupportSessionPhase::Connected {
                pointer: None,
                microphone_on: true,
                ..
            },
            ..
        }
    ));
}

#[test]
fn the_helpers_pointer_is_published() {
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
    mocks.helper_call_receiver.set_remote_support_session_state(RemoteSupportSessionState::Connected {
        pointer: Some(PixelRect { x: 640.0, y: 220.0, width: 40.0, height: 30.0 }),
        helper_voice: HelperVoice { microphone_on: true, level: 0.0 },
    });
    ai_support_session.advance();

    // Verify
    assert!(matches!(
        ai_support_session.state().phase,
        Phase::RemoteSupportSession {
            remote_support_session_phase: RemoteSupportSessionPhase::Connected {
                pointer: Some(PixelRect { x: 640.0, y: 220.0, width: 40.0, height: 30.0 }),
                ..
            },
            ..
        }
    ));
}

#[test]
fn a_click_outside_the_panel_hides_the_helpers_pointer() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::SetPanelArea(PixelRect { x: 700.0, y: 500.0, width: 500.0, height: 200.0 }));
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(1));
    ai_support_session.handle(Command::AnswerHelperCall);
    mocks.helper_call_receiver.set_remote_support_session_state(RemoteSupportSessionState::Connected {
        pointer: Some(PixelRect { x: 640.0, y: 220.0, width: 40.0, height: 30.0 }),
        helper_voice: HelperVoice { microphone_on: true, level: 0.0 },
    });
    ai_support_session.advance();

    // Exercise
    click_at(&mut ai_support_session, &mocks.pointer_observer, PixelPoint { x: 640.0, y: 220.0 });

    // Verify
    assert!(matches!(
        ai_support_session.state().phase,
        Phase::RemoteSupportSession {
            remote_support_session_phase: RemoteSupportSessionPhase::Connected { pointer: None, .. },
            ..
        }
    ));
}

#[test]
fn a_click_on_the_panel_keeps_the_helpers_pointer() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::SetPanelArea(PixelRect { x: 700.0, y: 500.0, width: 500.0, height: 200.0 }));
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(1));
    ai_support_session.handle(Command::AnswerHelperCall);
    mocks.helper_call_receiver.set_remote_support_session_state(RemoteSupportSessionState::Connected {
        pointer: Some(PixelRect { x: 640.0, y: 220.0, width: 40.0, height: 30.0 }),
        helper_voice: HelperVoice { microphone_on: true, level: 0.0 },
    });
    ai_support_session.advance();

    // Exercise
    click_at(&mut ai_support_session, &mocks.pointer_observer, PixelPoint { x: 800.0, y: 600.0 });

    // Verify
    assert!(matches!(
        ai_support_session.state().phase,
        Phase::RemoteSupportSession {
            remote_support_session_phase: RemoteSupportSessionPhase::Connected {
                pointer: Some(PixelRect { x: 640.0, y: 220.0, width: 40.0, height: 30.0 }),
                ..
            },
            ..
        }
    ));
}

#[test]
fn pointing_elsewhere_after_a_click_shows_the_new_pointer() {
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
        pointer: Some(PixelRect { x: 640.0, y: 220.0, width: 40.0, height: 30.0 }),
        helper_voice: HelperVoice { microphone_on: true, level: 0.0 },
    });
    ai_support_session.advance();
    click_at(&mut ai_support_session, &mocks.pointer_observer, PixelPoint { x: 640.0, y: 220.0 });

    // Exercise
    mocks.helper_call_receiver.set_remote_support_session_state(RemoteSupportSessionState::Connected {
        pointer: Some(PixelRect { x: 90.0, y: 700.0, width: 40.0, height: 30.0 }),
        helper_voice: HelperVoice { microphone_on: true, level: 0.0 },
    });
    ai_support_session.advance();

    // Verify
    assert!(matches!(
        ai_support_session.state().phase,
        Phase::RemoteSupportSession {
            remote_support_session_phase: RemoteSupportSessionPhase::Connected {
                pointer: Some(PixelRect { x: 90.0, y: 700.0, width: 40.0, height: 30.0 }),
                ..
            },
            ..
        }
    ));
}

#[test]
fn a_microphone_that_cannot_open_is_published_off() {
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

    // Exercise
    mocks.helper_call_receiver.set_microphone_available(false);
    ai_support_session.advance();

    // Verify
    assert!(matches!(
        ai_support_session.state().phase,
        Phase::RemoteSupportSession {
            remote_support_session_phase: RemoteSupportSessionPhase::Connected { microphone_on: false, .. },
            ..
        }
    ));
}

#[test]
fn turning_on_a_microphone_that_could_not_open_tries_it_again() {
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
    mocks.helper_call_receiver.set_microphone_available(false);
    ai_support_session.advance();

    // Exercise
    ai_support_session.handle(Command::SetMicrophoneOn(true));

    // Verify
    assert_eq!(mocks.helper_call_receiver.microphone_settings(), vec![true]);
}

#[test]
fn muting_publishes_the_microphone_off() {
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
    ai_support_session.handle(Command::SetMicrophoneOn(false));

    // Verify
    assert!(matches!(
        ai_support_session.state().phase,
        Phase::RemoteSupportSession {
            remote_support_session_phase: RemoteSupportSessionPhase::Connected { microphone_on: false, .. },
            ..
        }
    ));
}

#[test]
fn muting_and_unmuting_set_the_remote_support_sessions_microphone() {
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
    ai_support_session.handle(Command::SetMicrophoneOn(false));
    ai_support_session.handle(Command::SetMicrophoneOn(true));

    // Verify
    assert_eq!(mocks.helper_call_receiver.microphone_settings(), vec![false, true]);
}

#[test]
fn the_shortcut_during_a_remote_support_session_does_nothing() {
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
    ai_support_session.handle(Command::StartAiSupportSession);
    ai_support_session.handle(Command::FinishSpeaking);

    // Verify
    assert!(matches!(
        ai_support_session.state().phase,
        Phase::RemoteSupportSession { remote_support_session_phase: RemoteSupportSessionPhase::Connected { .. }, .. }
    ));
}

#[test]
fn cancelling_a_remote_support_session_keeps_it() {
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
    ai_support_session.handle(Command::Cancel);

    // Verify
    assert_eq!(mocks.helper_call_receiver.dropped_remote_support_sessions(), 0);
}

#[test]
fn the_helpers_voice_is_published() {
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
    mocks.helper_call_receiver.set_remote_support_session_state(RemoteSupportSessionState::Connected {
        pointer: None,
        helper_voice: HelperVoice { microphone_on: false, level: 0.25 },
    });
    ai_support_session.advance();

    // Verify
    assert!(matches!(
        ai_support_session.state().phase,
        Phase::RemoteSupportSession {
            remote_support_session_phase: RemoteSupportSessionPhase::Connected {
                helper_voice: HelperVoice { microphone_on: false, level: 0.25 },
                ..
            },
            ..
        }
    ));
}

#[test]
fn without_a_pointer_observer_a_click_keeps_the_helpers_pointer() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session_without_pointer_observer(Language::Italian, "");
    ai_support_session.handle(Command::SetPanelArea(PixelRect { x: 700.0, y: 500.0, width: 500.0, height: 200.0 }));
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(1));
    ai_support_session.handle(Command::AnswerHelperCall);
    mocks.helper_call_receiver.set_remote_support_session_state(RemoteSupportSessionState::Connected {
        pointer: Some(PixelRect { x: 640.0, y: 220.0, width: 40.0, height: 30.0 }),
        helper_voice: HelperVoice { microphone_on: true, level: 0.0 },
    });
    ai_support_session.advance();

    // Exercise
    click_at(&mut ai_support_session, &mocks.pointer_observer, PixelPoint { x: 640.0, y: 220.0 });

    // Verify
    assert!(matches!(
        ai_support_session.state().phase,
        Phase::RemoteSupportSession {
            remote_support_session_phase: RemoteSupportSessionPhase::Connected {
                pointer: Some(PixelRect { x: 640.0, y: 220.0, width: 40.0, height: 30.0 }),
                ..
            },
            ..
        }
    ));
}

#[test]
fn a_remote_support_session_that_connects_rings_the_rising_bell() {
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
    mocks.helper_call_receiver.set_remote_support_session_state(RemoteSupportSessionState::Connected {
        pointer: None,
        helper_voice: HelperVoice { microphone_on: true, level: 0.0 },
    });
    ai_support_session.advance();

    // Verify
    assert_eq!(mocks.sound_effect_player.played_sound_effects().last(), Some(&SoundEffect::BellRising));
}

#[test]
fn a_remote_support_session_still_connecting_rings_no_bell() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");

    // Exercise
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(1));
    ai_support_session.handle(Command::AnswerHelperCall);
    ai_support_session.advance();

    // Verify
    assert!(!mocks.sound_effect_player.played_sound_effects().contains(&SoundEffect::BellRising));
}

#[test]
fn a_remote_support_session_that_connects_with_the_sound_effects_off_rings_no_bell() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session_without_sound_effects(Language::Italian, "");
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(1));
    ai_support_session.handle(Command::AnswerHelperCall);

    // Exercise
    mocks.helper_call_receiver.set_remote_support_session_state(RemoteSupportSessionState::Connected {
        pointer: None,
        helper_voice: HelperVoice { microphone_on: true, level: 0.0 },
    });
    ai_support_session.advance();

    // Verify
    assert!(!mocks.sound_effect_player.played_sound_effects().contains(&SoundEffect::BellRising));
}
