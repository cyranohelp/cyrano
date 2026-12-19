//! How helper calls are received, and the commands that answer them.

use super::{HelperCallActivity, InterruptedGuidance};
use crate::logic::activity::Activity;
use crate::logic::{Context, transitions};
use crate::{Helper, HelperCall};

impl Activity {
    /// Rings `helper_call` while the panel is free: idle, or showing what
    /// ended an AI support session or a remote support session, or a missed
    /// call, which shows again after it. It rings too in place of a step or
    /// an indication, where a user who is stuck phones the helper: that shows
    /// again unless the user answers or presses the shortcut, with the missed
    /// call once the panel is free after the helper hangs up or a minute
    /// passes. While the user is
    /// busy, as the desktop app listens, transcribes, looks or checks, for
    /// seconds, or in a remote support session that connects or is
    /// connected, it does not ring: the helper hears that the user is busy,
    /// and the missed call shows once the panel is free. A new helper call of
    /// the helper whose helper call rings is ignored, so that a burst of them
    /// rings once; another helper's is refused as busy.
    pub(crate) fn receive_helper_call(self, helper_call: Box<dyn HelperCall>, context: &mut Context) -> Activity {
        let helper = helper_call.helper();
        match self {
            Activity::HelperCall(helper_call_activity) => {
                if helper_call_activity.helper.id != helper.id {
                    helper_call.refuse_as_busy();
                    context.missed_call_helper = Some(helper);
                }
                Activity::HelperCall(helper_call_activity)
            }
            Activity::RemoteSupportSession(remote_support_session_activity)
                if remote_support_session_activity.live() =>
            {
                helper_call.refuse_as_busy();
                context.missed_call_helper = Some(helper);
                Activity::RemoteSupportSession(remote_support_session_activity)
            }
            Activity::MissedCall { helper: missed_call_helper } => {
                context.forget_missed_call_of(&helper.id);
                if missed_call_helper.id != helper.id && context.missed_call_helper.is_none() {
                    context.missed_call_helper = Some(missed_call_helper);
                }
                HelperCallActivity::ring(helper_call, helper, None, context)
            }
            // The update offer comes back once the panel is free again.
            Activity::Idle
            | Activity::UpdateOffer
            | Activity::NotHeard
            | Activity::Done { .. }
            | Activity::CannotHelp
            | Activity::Problem { .. }
            | Activity::RemoteSupportSession(_) => {
                // The screens that ended something close, and the voice stops.
                transitions::return_to_idle(context);
                context.forget_missed_call_of(&helper.id);
                HelperCallActivity::ring(helper_call, helper, None, context)
            }
            Activity::ClickStep(click_step_activity) => {
                ring_in_place_of(InterruptedGuidance::ClickStep(click_step_activity), helper_call, helper, context)
            }
            Activity::ManualStep { number, step } => {
                ring_in_place_of(InterruptedGuidance::ManualStep { number, step }, helper_call, helper, context)
            }
            Activity::Indication(indication_activity) => {
                ring_in_place_of(InterruptedGuidance::Indication(indication_activity), helper_call, helper, context)
            }
            busy_activity @ (Activity::Listening(_)
            | Activity::Transcribing(_)
            | Activity::AwaitingGuidance { .. }
            | Activity::Hiding { .. }
            | Activity::Settling(_)
            | Activity::WaitingToLook { .. }) => {
                helper_call.refuse_as_busy();
                context.missed_call_helper = Some(helper);
                busy_activity
            }
        }
    }

    pub(crate) fn answer_helper_call(self, context: &mut Context) -> Activity {
        match self {
            Activity::HelperCall(helper_call_activity) => helper_call_activity.answer(context),
            other_activity @ (Activity::Idle
            | Activity::Listening(_)
            | Activity::Transcribing(_)
            | Activity::NotHeard
            | Activity::AwaitingGuidance { .. }
            | Activity::ClickStep(_)
            | Activity::ManualStep { .. }
            | Activity::Indication(_)
            | Activity::Hiding { .. }
            | Activity::Settling(_)
            | Activity::WaitingToLook { .. }
            | Activity::Done { .. }
            | Activity::CannotHelp
            | Activity::RemoteSupportSession(_)
            | Activity::MissedCall { .. }
            | Activity::UpdateOffer
            | Activity::Problem { .. }) => other_activity,
        }
    }

    pub(crate) fn decline_helper_call(self, context: &mut Context) -> Activity {
        match self {
            Activity::HelperCall(helper_call_activity) => helper_call_activity.decline(context),
            other_activity @ (Activity::Idle
            | Activity::Listening(_)
            | Activity::Transcribing(_)
            | Activity::NotHeard
            | Activity::AwaitingGuidance { .. }
            | Activity::ClickStep(_)
            | Activity::ManualStep { .. }
            | Activity::Indication(_)
            | Activity::Hiding { .. }
            | Activity::Settling(_)
            | Activity::WaitingToLook { .. }
            | Activity::Done { .. }
            | Activity::CannotHelp
            | Activity::RemoteSupportSession(_)
            | Activity::MissedCall { .. }
            | Activity::UpdateOffer
            | Activity::Problem { .. }) => other_activity,
        }
    }
}

/// Rings `helper_call` of `helper` in place of `interrupted_guidance`, the
/// step or the indication that the panel showed.
fn ring_in_place_of(
    interrupted_guidance: InterruptedGuidance,
    helper_call: Box<dyn HelperCall>,
    helper: Helper,
    context: &mut Context,
) -> Activity {
    context.forget_missed_call_of(&helper.id);
    HelperCallActivity::ring(helper_call, helper, Some(interrupted_guidance), context)
}
