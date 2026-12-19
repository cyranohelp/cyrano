use std::sync::{Mutex, PoisonError};

use cyrano_ai_support_session::{Phase, PublishedState};

/// Set to any value, in a build with the feature `development-server-urls`,
/// it makes the desktop app log the states its AI support session publishes,
/// whole. For the smoke test of the installed desktop app, which reads what
/// the desktop app did from them. A release ignores it: a whole state may
/// hold what the user said or what the screen showed.
const LOG_STATES_VARIABLE: &str = "CYRANO_LOG_STATES";

/// Logs the name of each phase that `published_state` publishes, as a line
/// beginning with `cyrano: phase: `, but not what it holds, which may be
/// what the user said or what the screen showed. In a build with the feature
/// `development-server-urls`, when the environment sets
/// [`LOG_STATES_VARIABLE`], it also writes every state whole to the
/// standard error, as one line beginning with `cyrano: state: `.
pub(crate) fn log_published_states(published_state: &PublishedState) {
    let logs_whole_states = cfg!(feature = "development-server-urls")
        && std::env::var_os(LOG_STATES_VARIABLE).is_some_and(|value| !value.is_empty());
    let logged_published_state = published_state.clone();
    // The listening phase publishes the microphone's levels at every advance.
    let last_phase_name = Mutex::new("");
    published_state.add_listener(move || {
        let state = logged_published_state.current();
        let phase_name = phase_name(&state.phase);
        let mut last_phase_name = last_phase_name.lock().unwrap_or_else(PoisonError::into_inner);
        if *last_phase_name != phase_name {
            eprintln!("cyrano: phase: {phase_name}");
            *last_phase_name = phase_name;
        }
        if logs_whole_states {
            eprintln!("cyrano: state: {state:?}");
        }
    });
}

fn phase_name(phase: &Phase) -> &'static str {
    match phase {
        Phase::Idle => "Idle",
        Phase::Listening { .. } => "Listening",
        Phase::Transcribing => "Transcribing",
        Phase::NotHeard => "NotHeard",
        Phase::Looking { .. } => "Looking",
        Phase::Hidden => "Hidden",
        Phase::Checking { .. } => "Checking",
        Phase::ClickStep { .. } => "ClickStep",
        Phase::ManualStep { .. } => "ManualStep",
        Phase::Indication { .. } => "Indication",
        Phase::Done { .. } => "Done",
        Phase::CannotHelp => "CannotHelp",
        Phase::RemoteSupportSession { .. } => "RemoteSupportSession",
        Phase::HelperCall { .. } => "HelperCall",
        Phase::MissedCall { .. } => "MissedCall",
        Phase::UpdateOffer => "UpdateOffer",
        Phase::Problem { .. } => "Problem",
    }
}
