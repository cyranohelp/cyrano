use cyrano_ai_support_session::{Phase, Problem, RemoteSupportSessionPhase, Voice};

use crate::panel::pills::Pill;

/// The pills of `phase`, from left to right: "Close" or "Cancel" before
/// "Try again"; "Decline" before "Answer". "Repeat" is there only when the
/// voice is on.
pub(crate) fn pills_for_phase(phase: &Phase, voice: Voice) -> Vec<Pill> {
    let repeat = match voice {
        Voice::Off => None,
        Voice::Silent => Some(Pill::Repeat),
        Voice::Speaking => Some(Pill::Reading),
    };
    match phase {
        Phase::Listening { .. } | Phase::Transcribing | Phase::Looking { .. } | Phase::Checking { .. } => {
            vec![Pill::Cancel]
        }
        Phase::ClickStep { .. } | Phase::ManualStep { .. } => repeat.into_iter().chain([Pill::Cancel]).collect(),
        // There is nothing to do or cancel: it can only be closed.
        Phase::Indication { .. } => repeat.into_iter().chain([Pill::Close]).collect(),
        Phase::NotHeard => vec![Pill::Cancel, Pill::Retry],
        Phase::Done { .. } => vec![Pill::Close],
        Phase::CannotHelp => vec![Pill::Close],
        // Trying again cannot fix the other problems.
        Phase::Problem { problem: Problem::Other | Problem::ScreenNotShared | Problem::OtherScreenShared } => {
            vec![Pill::Close, Pill::Retry]
        }
        Phase::Problem {
            problem:
                Problem::AllowanceExhausted
                | Problem::DesktopAppOutdated
                | Problem::SignedOut
                | Problem::NoPlan
                | Problem::ConversationExpired
                | Problem::ProviderKeyRefused
                | Problem::ReasoningLevelRefused,
        } => vec![Pill::Close],
        Phase::RemoteSupportSession { remote_support_session_phase, .. } => match remote_support_session_phase {
            RemoteSupportSessionPhase::Connecting { microphone_on: true }
            | RemoteSupportSessionPhase::Connected { microphone_on: true, .. } => vec![Pill::MicrophoneOn, Pill::End],
            RemoteSupportSessionPhase::Connecting { microphone_on: false }
            | RemoteSupportSessionPhase::Connected { microphone_on: false, .. } => {
                vec![Pill::MicrophoneOff, Pill::End]
            }
            // The helper calls again: the user cannot from the desktop app.
            RemoteSupportSessionPhase::NotConnected | RemoteSupportSessionPhase::Ended => vec![Pill::Close],
        },
        Phase::HelperCall { .. } => vec![Pill::Decline, Pill::Answer],
        // The user calls the helper back by phone, not from the desktop app.
        Phase::MissedCall { .. } => vec![Pill::Close],
        // Leaving it for later is the way to close it.
        Phase::UpdateOffer => vec![Pill::PostponeUpdate, Pill::InstallUpdate],
        Phase::Idle | Phase::Hidden => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use cyrano_ai_support_session::Helper;

    use super::*;

    #[test]
    fn a_ringing_helper_call_offers_to_decline_it_before_answering_it() {
        // Setup SUT
        let phase = Phase::HelperCall {
            helper: Helper { id: "andrea-id".to_string(), name: "Andrea".to_string(), photo: None },
        };

        // Exercise
        let pills = pills_for_phase(&phase, Voice::Silent);

        // Verify
        assert_eq!(pills, vec![Pill::Decline, Pill::Answer]);
    }

    #[test]
    fn a_remote_support_session_that_connects_offers_the_microphone_and_the_end_as_once_connected() {
        // Setup SUT
        let phase = Phase::RemoteSupportSession {
            helper: Helper { id: "andrea-id".to_string(), name: "Andrea".to_string(), photo: None },
            remote_support_session_phase: RemoteSupportSessionPhase::Connecting { microphone_on: true },
        };

        // Exercise
        let pills = pills_for_phase(&phase, Voice::Silent);

        // Verify
        assert_eq!(pills, vec![Pill::MicrophoneOn, Pill::End]);
    }

    #[test]
    fn a_remote_support_session_that_could_not_connect_offers_only_to_close_it() {
        // Setup SUT
        let phase = Phase::RemoteSupportSession {
            helper: Helper { id: "andrea-id".to_string(), name: "Andrea".to_string(), photo: None },
            remote_support_session_phase: RemoteSupportSessionPhase::NotConnected,
        };

        // Exercise
        let pills = pills_for_phase(&phase, Voice::Silent);

        // Verify
        assert_eq!(pills, vec![Pill::Close]);
    }

    #[test]
    fn an_update_offer_offers_to_leave_it_for_later_or_install_it() {
        // Exercise
        let pills = pills_for_phase(&Phase::UpdateOffer, Voice::Off);

        // Verify
        assert_eq!(pills, vec![Pill::PostponeUpdate, Pill::InstallUpdate]);
    }

    #[test]
    fn a_missed_call_offers_only_to_close_it() {
        // Setup SUT
        let phase = Phase::MissedCall {
            helper: Helper { id: "andrea-id".to_string(), name: "Andrea".to_string(), photo: None },
        };

        // Exercise
        let pills = pills_for_phase(&phase, Voice::Off);

        // Verify
        assert_eq!(pills, vec![Pill::Close]);
    }
}
