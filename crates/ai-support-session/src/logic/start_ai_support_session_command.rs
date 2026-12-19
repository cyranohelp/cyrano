use crate::Problem;
use crate::logic::activity::{Activity, Retry};
use crate::logic::{Context, transitions};

impl Activity {
    /// The tray menu's first item, or the shortcut: see
    /// [`crate::Command::StartAiSupportSession`]. A helper call that rings
    /// is set aside as busy, and its missed call shows once the AI support
    /// session ends; the step or the indication that it rang in place of, if
    /// any, ends with its AI support session.
    pub(crate) fn start_ai_support_session(self, context: &mut Context) -> Activity {
        match self {
            Activity::Idle => transitions::start_ai_support_session(false, context),
            // The update offer comes back once the AI support session ends.
            Activity::MissedCall { .. } | Activity::UpdateOffer => transitions::start_ai_support_session(true, context),
            Activity::HelperCall(helper_call_activity) => {
                helper_call_activity.set_aside(context);
                transitions::start_ai_support_session(true, context)
            }
            // Starting an AI support session after the desktop app did not hear, or could
            // not listen, is the same as Retry.
            Activity::NotHeard | Activity::Problem { problem: Problem::Other, retry: Retry::Listening } => {
                transitions::start_listening(context)
            }
            // A follow-up question about the same screen, in the same
            // conversation: the AI support session goes on.
            Activity::Indication(_) => transitions::start_listening(context),
            // Already heard; the microphone is the remote support
            // session's; or a new one would meet the same problem.
            busy_activity @ (Activity::Listening(_)
            | Activity::Transcribing(_)
            | Activity::RemoteSupportSession(_)
            | Activity::Problem {
                problem:
                    Problem::AllowanceExhausted
                    | Problem::DesktopAppOutdated
                    | Problem::SignedOut
                    | Problem::NoPlan
                    | Problem::ProviderKeyRefused
                    | Problem::ReasoningLevelRefused,
                ..
            }) => busy_activity,
            // A step, a problem or a look that the user cannot see or
            // follow never keeps them from asking again.
            Activity::AwaitingGuidance { .. }
            | Activity::ClickStep(_)
            | Activity::ManualStep { .. }
            | Activity::Hiding { .. }
            | Activity::Settling(_)
            | Activity::WaitingToLook { .. }
            | Activity::Done { .. }
            | Activity::CannotHelp
            | Activity::Problem {
                problem:
                    Problem::Other | Problem::ConversationExpired | Problem::ScreenNotShared | Problem::OtherScreenShared,
                ..
            } => transitions::start_ai_support_session(true, context),
        }
    }
}
