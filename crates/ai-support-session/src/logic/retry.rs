use crate::Problem;
use crate::logic::activity::{Activity, Retry};
use crate::logic::{Context, looking, transitions};

/// The user pressed Retry: after what the desktop app did not hear, or a
/// problem that trying again may fix, it listens or looks again. Elsewhere
/// Retry changes nothing.
pub(crate) fn retry(activity: Activity, context: &mut Context) -> Activity {
    match activity {
        // Looking again asks the user again for the screen, where the
        // system asks.
        Activity::NotHeard
        | Activity::Problem {
            problem: Problem::Other | Problem::ScreenNotShared | Problem::OtherScreenShared,
            retry: Retry::Listening,
        } => transitions::start_listening(context),
        Activity::Problem {
            problem: Problem::Other | Problem::ScreenNotShared | Problem::OtherScreenShared,
            retry: Retry::Looking(look),
        } => looking::begin(look, context),
        // Retrying cannot fix the other problems: the panel offers no
        // Retry for them.
        other_activity @ (Activity::Idle
        | Activity::Listening(_)
        | Activity::Transcribing(_)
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
        | Activity::HelperCall(_)
        | Activity::MissedCall { .. }
        | Activity::UpdateOffer
        | Activity::Problem {
            problem:
                Problem::AllowanceExhausted
                | Problem::DesktopAppOutdated
                | Problem::SignedOut
                | Problem::NoPlan
                | Problem::ConversationExpired
                | Problem::ProviderKeyRefused
                | Problem::ReasoningLevelRefused,
            ..
        }) => other_activity,
    }
}
