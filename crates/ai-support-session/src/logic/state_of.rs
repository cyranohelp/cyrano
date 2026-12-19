use crate::logic::looking::Look;
use crate::logic::{Activity, Context};
use crate::{Phase, State};

/// The state that the AI support session publishes for `activity`.
pub(crate) fn state_of(activity: &Activity, context: &Context) -> State {
    let update_waiting = context
        .requirements
        .update_installer
        .as_ref()
        .is_some_and(|update_installer| update_installer.has_waiting_update());
    State { phase: phase(activity, context), voice: context.voice(), update_waiting }
}

fn phase(activity: &Activity, context: &Context) -> Phase {
    match activity {
        Activity::Idle => Phase::Idle,
        Activity::Listening(listening) => {
            Phase::Listening { levels: listening.levels(), transcript: listening.transcript() }
        }
        Activity::Transcribing(_) => Phase::Transcribing,
        Activity::NotHeard => Phase::NotHeard,
        Activity::AwaitingGuidance { look: Look::First | Look::NewRequest, .. } => {
            Phase::Looking { request: context.record.heard_request(), told_to_wait: context.record.told_to_wait }
        }
        Activity::AwaitingGuidance { look: Look::AfterStep, .. } => {
            Phase::Checking { told_to_wait: context.record.told_to_wait, screenshot_taken: true }
        }
        Activity::WaitingToLook { .. } => {
            Phase::Checking { told_to_wait: context.record.told_to_wait, screenshot_taken: false }
        }
        Activity::Settling(_) if !context.requirements.screen_capturer.shows_desktop_app() => {
            Phase::Checking { told_to_wait: context.record.told_to_wait, screenshot_taken: false }
        }
        Activity::Hiding { .. } | Activity::Settling(_) => Phase::Hidden,
        Activity::ClickStep(click_step_activity) => Phase::ClickStep {
            number: click_step_activity.number,
            step: click_step_activity.step.clone(),
            ends_with_next_button: click_step_activity.ends_with_next_button,
        },
        Activity::ManualStep { number, step } => Phase::ManualStep { number: *number, step: step.clone() },
        Activity::Indication(indication_activity) => {
            Phase::Indication { indication: indication_activity.indication.clone() }
        }
        Activity::Done { message, .. } => Phase::Done { message: message.clone() },
        Activity::CannotHelp => Phase::CannotHelp,
        Activity::RemoteSupportSession(remote_support_session_activity) => remote_support_session_activity.phase(),
        Activity::HelperCall(helper_call_activity) => Phase::HelperCall { helper: helper_call_activity.helper.clone() },
        Activity::MissedCall { helper } => Phase::MissedCall { helper: helper.clone() },
        Activity::UpdateOffer => Phase::UpdateOffer,
        Activity::Problem { problem, .. } => Phase::Problem { problem: *problem },
    }
}
