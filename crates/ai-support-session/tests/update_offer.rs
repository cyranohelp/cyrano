mod common;

use std::time::Duration;

use common::Mocks;
use cyrano_ai_support_session::{Command, Helper, Language, Phase, RequirementError};

#[test]
fn a_waiting_update_is_offered_while_idle() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");

    // Exercise
    mocks.update_installer.set_update_waiting(true);
    ai_support_session.advance();

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::UpdateOffer);
}

#[test]
fn a_waiting_update_is_not_offered_during_an_ai_support_session() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    mocks.update_installer.set_update_waiting(true);
    ai_support_session.advance();

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::Listening { .. }));
}

#[test]
fn a_waiting_update_is_offered_once_the_ai_support_session_ends() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    mocks.update_installer.set_update_waiting(true);
    ai_support_session.advance();

    // Exercise
    ai_support_session.handle(Command::Cancel);
    ai_support_session.advance();

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::UpdateOffer);
}

#[test]
fn a_missed_call_shows_before_the_update_offer() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    mocks.update_installer.set_update_waiting(true);
    ai_support_session.advance();

    // Exercise
    ai_support_session.handle(Command::Cancel);
    ai_support_session.advance();

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::MissedCall { .. }));
}

#[test]
fn installing_the_offered_update_tells_the_update_installer() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.update_installer.set_update_waiting(true);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.advance();

    // Exercise
    ai_support_session.handle(Command::InstallUpdate);

    // Verify
    assert_eq!(mocks.update_installer.installs(), 1);
}

#[test]
fn installing_the_offered_update_closes_the_panel() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.update_installer.set_update_waiting(true);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.advance();

    // Exercise
    ai_support_session.handle(Command::InstallUpdate);
    ai_support_session.advance();

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Idle);
}

#[test]
fn installing_from_the_tray_menu_during_an_ai_support_session_tells_the_update_installer() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    mocks.update_installer.set_update_waiting(true);

    // Exercise
    ai_support_session.handle(Command::InstallUpdate);

    // Verify
    assert_eq!(mocks.update_installer.installs(), 1);
}

#[test]
fn installing_from_the_tray_menu_during_an_ai_support_session_lets_it_go_on() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    mocks.update_installer.set_update_waiting(true);

    // Exercise
    ai_support_session.handle(Command::InstallUpdate);

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::Listening { .. }));
}

#[test]
fn installing_when_no_update_waits_tells_the_update_installer_nothing() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");

    // Exercise
    ai_support_session.handle(Command::InstallUpdate);

    // Verify
    assert_eq!(mocks.update_installer.installs(), 0);
}

#[test]
fn an_update_left_for_later_still_waits_for_the_tray_menu() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.update_installer.set_update_waiting(true);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.advance();

    // Exercise
    ai_support_session.handle(Command::PostponeUpdate);
    ai_support_session.advance();

    // Verify
    assert!(ai_support_session.state().update_waiting);
}

#[test]
fn a_desktop_app_that_the_server_no_longer_serves_installs_the_waiting_update_without_asking() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.speech_recognizer.push_failure(RequirementError::DesktopAppOutdated);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);
    mocks.update_installer.set_update_waiting(true);

    // Exercise
    ai_support_session.handle(Command::FinishSpeaking);
    ai_support_session.advance();

    // Verify
    assert_eq!(mocks.update_installer.installs(), 1);
}

#[test]
fn an_update_left_for_later_is_not_offered_again_within_a_day() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.update_installer.set_update_waiting(true);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.advance();
    ai_support_session.handle(Command::PostponeUpdate);

    // Exercise
    mocks.clock.advance(Duration::from_secs(23 * 60 * 60));
    ai_support_session.advance();

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Idle);
}

#[test]
fn an_update_left_for_later_is_offered_again_a_day_later() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.update_installer.set_update_waiting(true);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.advance();
    ai_support_session.handle(Command::PostponeUpdate);

    // Exercise
    mocks.clock.advance(Duration::from_secs(24 * 60 * 60));
    ai_support_session.advance();

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::UpdateOffer);
}

#[test]
fn asking_for_help_while_an_update_is_offered_starts_listening() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.update_installer.set_update_waiting(true);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.advance();

    // Exercise
    ai_support_session.handle(Command::StartAiSupportSession);

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::Listening { .. }));
}

#[test]
fn a_helper_call_rings_in_place_of_the_update_offer() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.update_installer.set_update_waiting(true);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.advance();

    // Exercise
    mocks.helper_call_receiver.receive_helper_call(Helper {
        id: "andrea-id".to_string(),
        name: "Andrea".to_string(),
        photo: None,
    });
    ai_support_session.advance();

    // Verify
    assert!(matches!(ai_support_session.state().phase, Phase::HelperCall { .. }));
}

#[test]
fn an_update_that_no_longer_waits_closes_the_offer() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.update_installer.set_update_waiting(true);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.advance();

    // Exercise
    mocks.update_installer.set_update_waiting(false);
    ai_support_session.advance();

    // Verify
    assert_eq!(ai_support_session.state().phase, Phase::Idle);
}

#[test]
fn the_state_says_that_an_update_waits_during_an_ai_support_session() {
    // Setup mocks
    let mocks = Mocks::new();

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.handle(Command::StartAiSupportSession);

    // Exercise
    mocks.update_installer.set_update_waiting(true);

    // Verify
    assert!(ai_support_session.state().update_waiting);
}

#[test]
fn a_replacement_keeps_the_update_left_for_later_hidden_for_the_rest_of_the_day() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.update_installer.set_update_waiting(true);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.advance();
    ai_support_session.handle(Command::PostponeUpdate);
    mocks.clock.advance(Duration::from_secs(60 * 60));
    let mut replacement = mocks.ai_support_session(Language::Italian, "");

    // Exercise
    replacement.take_over_from(&ai_support_session);
    mocks.clock.advance(Duration::from_secs(22 * 60 * 60));
    replacement.advance();

    // Verify
    assert_eq!(replacement.state().phase, Phase::Idle);
}

#[test]
fn a_replacement_offers_the_update_left_for_later_once_the_day_is_over() {
    // Setup mocks
    let mocks = Mocks::new();
    mocks.update_installer.set_update_waiting(true);

    // Setup SUT
    let mut ai_support_session = mocks.ai_support_session(Language::Italian, "");
    ai_support_session.advance();
    ai_support_session.handle(Command::PostponeUpdate);
    mocks.clock.advance(Duration::from_secs(60 * 60));
    let mut replacement = mocks.ai_support_session(Language::Italian, "");

    // Exercise
    replacement.take_over_from(&ai_support_session);
    mocks.clock.advance(Duration::from_secs(23 * 60 * 60));
    replacement.advance();

    // Verify
    assert_eq!(replacement.state().phase, Phase::UpdateOffer);
}
