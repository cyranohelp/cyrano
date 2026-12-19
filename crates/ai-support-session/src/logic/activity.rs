use std::time::Duration;

use crate::logic::checking::{self, Settling};
use crate::logic::click_step_activity::ClickStepActivity;
use crate::logic::helper_call::HelperCallActivity;
use crate::logic::indication::IndicationActivity;
use crate::logic::listening::{self, Listening};
use crate::logic::looking::{self, Look};
use crate::logic::remote_support_session::RemoteSupportSessionActivity;
use crate::logic::timing::DONE_SHOWN_FOR;
use crate::logic::{Context, transitions, update_offer};
use crate::{GuidanceInLanguage, Helper, ManualStep, Pending, Problem, Request, RequirementError};

/// What the AI support session is doing now. Every activity knows what follows it. The
/// commands it handles are in `activity_commands`, `start_ai_support_session_command`,
/// `remote_support_session_commands`, `helper_call_commands` and
/// `update_offer_commands`.
#[derive(Default)]
pub(crate) enum Activity {
    #[default]
    Idle,
    Listening(Listening),
    Transcribing(Pending<Result<Option<Request>, RequirementError>>),
    NotHeard,
    AwaitingGuidance {
        look: Look,
        pending_guidance: Pending<Result<GuidanceInLanguage, RequirementError>>,
    },
    ClickStep(ClickStepActivity),
    ManualStep {
        number: u32,
        step: ManualStep,
    },
    Indication(IndicationActivity),
    /// The desktop app fades out before the screen is captured, when screenshots
    /// show it.
    Hiding {
        look: Look,
        until: Duration,
    },
    Settling(Settling),
    WaitingToLook {
        until: Duration,
    },
    Done {
        message: Option<String>,
        since: Duration,
    },
    CannotHelp,
    RemoteSupportSession(RemoteSupportSessionActivity),
    HelperCall(HelperCallActivity),
    /// The missed call of a helper: their helper call that rang without an
    /// answer, that they hung up, or that came while the user was busy.
    MissedCall {
        helper: Helper,
    },
    /// The panel offers the update that waits for the user's yes.
    UpdateOffer,
    Problem {
        problem: Problem,
        /// What Retry does, which `Problem::Other` and the problems of the
        /// screen offer.
        retry: Retry,
    },
}

/// What Retry does after a problem.
#[derive(Clone, Copy)]
pub(crate) enum Retry {
    Listening,
    Looking(Look),
}

impl Activity {
    pub(crate) fn advance(self, context: &mut Context) -> Activity {
        match self {
            // The missed call of a helper who called while the panel was busy
            // shows once it is free, and then the waiting update.
            Activity::Idle => match context.missed_call_helper.take() {
                Some(helper) => Activity::MissedCall { helper },
                None if update_offer::offers_update(context) => Activity::UpdateOffer,
                None => Activity::Idle,
            },
            Activity::Listening(listening) => listening::advance(listening, context),
            Activity::Transcribing(pending_request) => listening::advance_transcribing(pending_request, context),
            Activity::NotHeard => Activity::NotHeard,
            Activity::AwaitingGuidance { look, pending_guidance } => {
                looking::advance_awaiting_guidance(look, pending_guidance, context)
            }
            Activity::ClickStep(click_step_activity) => click_step_activity.advance(context),
            Activity::ManualStep { number, step } => Activity::ManualStep { number, step },
            Activity::Indication(indication_activity) => indication_activity.advance(context),
            Activity::Hiding { look, until } => looking::advance_hiding(look, until, context),
            Activity::Settling(settling) => checking::advance_settling(settling, context),
            Activity::WaitingToLook { until } => checking::advance_waiting_to_look(until, context),
            Activity::Done { message, since } => {
                if (context.now() - since) >= DONE_SHOWN_FOR {
                    transitions::return_to_idle(context)
                } else {
                    Activity::Done { message, since }
                }
            }
            Activity::CannotHelp => Activity::CannotHelp,
            Activity::RemoteSupportSession(remote_support_session_activity) => {
                remote_support_session_activity.advance(context)
            }
            Activity::HelperCall(helper_call_activity) => helper_call_activity.advance(context),
            Activity::MissedCall { helper } => Activity::MissedCall { helper },
            Activity::UpdateOffer => update_offer::advance(context),
            Activity::Problem { problem, retry } => Activity::Problem { problem, retry },
        }
    }
}
