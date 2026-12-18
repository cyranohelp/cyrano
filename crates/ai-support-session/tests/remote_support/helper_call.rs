use std::time::Duration;

use crate::common::{Mocks, advance_for};
use cyrano_ai_support_session::{Command, Helper, Language, Phase, RemoteSupportSessionPhase, SoundEffect};
use cyrano_scripted_helper_call_receiver::HelperCallReply;

#[test]
fn a_helper_call_while_idle_rings_with_the_desktop_apps_own_helper() {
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

    // Verify
    assert_eq!(
        ai_support_session.state().phase,
        Phase::HelperCall { helper: Helper { id: "andrea-id".to_string(), name: "Andrea".to_string(), photo: None } }
    );
}

#[test]
fn a_helper_call_that_rings_tells_the_helper() {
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

    // Verify
    assert_eq!(mocks.helper_call_receiver.helper_call_replies(), vec![vec![HelperCallReply::Ringing]]);
}

#[test]
fn a_helper_call_plays_the_ringtone() {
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

    // Verify
    assert_eq!(mocks.sound_effect_player.played_sound_effects(), vec![SoundEffect::Ringtone]);
}

#[test]
fn a_helper_call_with_the_sound_effects_off_still_plays_the_ringtone() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session_without_sound_effects(Language::Italian, "");

    // Exercise
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();

    // Verify
    assert_eq!(mocks.sound_effect_player.played_sound_effects(), vec![SoundEffect::Ringtone]);
}

#[test]
fn a_helper_call_still_ringing_four_seconds_later_plays_the_ringtone_again() {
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

    // Exercise
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(4));

    // Verify
    assert_eq!(mocks.sound_effect_player.played_sound_effects(), vec![SoundEffect::Ringtone, SoundEffect::Ringtone]);
}

#[test]
fn answering_a_helper_call_opens_a_remote_support_session_with_the_helper_that_connects() {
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

    // Exercise
    ai_support_session.handle(Command::AnswerHelperCall);

    // Verify
    assert_eq!(
        ai_support_session.state().phase,
        Phase::RemoteSupportSession {
            helper: Helper { id: "andrea-id".to_string(), name: "Andrea".to_string(), photo: None },
            remote_support_session_phase: RemoteSupportSessionPhase::Connecting { microphone_on: true },
        }
    );
}

#[test]
fn answering_a_helper_call_tells_the_helper() {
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

    // Exercise
    ai_support_session.handle(Command::AnswerHelperCall);

    // Verify
    assert_eq!(
        mocks.helper_call_receiver.helper_call_replies(),
        vec![vec![HelperCallReply::Ringing, HelperCallReply::Answered]]
    );
}

#[test]
fn answering_a_helper_call_in_its_first_second_of_ringing_is_ignored() {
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

    // Exercise
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_millis(900));
    ai_support_session.handle(Command::AnswerHelperCall);
    ai_support_session.advance();

    // Verify
    assert_eq!(
        ai_support_session.state().phase,
        Phase::HelperCall { helper: Helper { id: "andrea-id".to_string(), name: "Andrea".to_string(), photo: None } }
    );
}

#[test]
fn declining_a_helper_call_returns_to_idle() {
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

    // Exercise
    ai_support_session.handle(Command::DeclineHelperCall);
    ai_support_session.advance();

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Idle);
}

#[test]
fn declining_a_helper_call_tells_the_helper() {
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

    // Exercise
    ai_support_session.handle(Command::DeclineHelperCall);

    // Verify
    assert_eq!(
        mocks.helper_call_receiver.helper_call_replies(),
        vec![vec![HelperCallReply::Ringing, HelperCallReply::Declined]]
    );
}

#[test]
fn a_helper_call_that_rings_a_minute_shows_as_missed() {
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

    // Exercise
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(60));

    // Verify
    assert_eq!(
        ai_support_session.state().phase,
        Phase::MissedCall { helper: Helper { id: "andrea-id".to_string(), name: "Andrea".to_string(), photo: None } }
    );
}

#[test]
fn a_helper_call_that_rings_a_minute_tells_the_helper_that_nobody_answered() {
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

    // Exercise
    advance_for(&mut ai_support_session, &mocks.clock, Duration::from_secs(60));

    // Verify
    assert_eq!(
        mocks.helper_call_receiver.helper_call_replies(),
        vec![vec![HelperCallReply::Ringing, HelperCallReply::NotAnswered]]
    );
}

#[test]
fn a_helper_call_whose_helper_hangs_up_shows_as_missed() {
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

    // Exercise
    mocks.helper_call_receiver.hang_up_helper_call();
    ai_support_session.advance();

    // Verify
    assert_eq!(
        ai_support_session.state().phase,
        Phase::MissedCall { helper: Helper { id: "andrea-id".to_string(), name: "Andrea".to_string(), photo: None } }
    );
}

#[test]
fn cancelling_a_helper_call_that_rings_keeps_it_ringing() {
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

    // Exercise
    ai_support_session.handle(Command::Cancel);

    // Verify
    assert_eq!(
        ai_support_session.state().phase,
        Phase::HelperCall { helper: Helper { id: "andrea-id".to_string(), name: "Andrea".to_string(), photo: None } }
    );
}

#[test]
fn closing_a_missed_call_returns_to_idle() {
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
    mocks.helper_call_receiver.hang_up_helper_call();
    ai_support_session.advance();

    // Exercise
    ai_support_session.handle(Command::Close);
    ai_support_session.advance();

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Idle);
}

#[test]
fn a_helper_call_after_a_missed_call_rings() {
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
    mocks.helper_call_receiver.hang_up_helper_call();
    ai_support_session.advance();

    // Exercise
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "marta-id".to_string(),
        name: "Marta".to_string(),
        photo: None,
    });
    ai_support_session.advance();

    // Verify
    assert_eq!(
        ai_support_session.state().phase,
        Phase::HelperCall { helper: Helper { id: "marta-id".to_string(), name: "Marta".to_string(), photo: None } }
    );
}
