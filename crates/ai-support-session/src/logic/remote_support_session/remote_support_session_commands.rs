//! The commands of remote support sessions.

use crate::logic::Context;
use crate::logic::activity::Activity;

impl Activity {
    pub(crate) fn end_remote_support_session(self, context: &mut Context) -> Activity {
        match self {
            Activity::RemoteSupportSession(remote_support_session_activity) => {
                remote_support_session_activity.end(context)
            }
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
            | Activity::HelperCall(_)
            | Activity::MissedCall { .. }
            | Activity::UpdateOffer
            | Activity::Problem { .. }) => other_activity,
        }
    }

    pub(crate) fn set_microphone_on(self, microphone_on: bool) -> Activity {
        match self {
            Activity::RemoteSupportSession(remote_support_session_activity) => {
                remote_support_session_activity.set_microphone_on(microphone_on)
            }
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
            | Activity::HelperCall(_)
            | Activity::MissedCall { .. }
            | Activity::UpdateOffer
            | Activity::Problem { .. }) => other_activity,
        }
    }
}
