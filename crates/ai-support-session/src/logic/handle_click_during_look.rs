use crate::logic::activity::Activity;
use crate::logic::{Context, spoken_text};

/// The user clicked while the desktop app awaits the answer about the
/// screenshot of a look: the overlay caught the click, and the AI support
/// session tells the user, once a look, to wait for its answer, which the
/// screen they would have changed would make out of date. Elsewhere the click
/// changes nothing.
pub(crate) fn handle_click_during_look(activity: Activity, context: &mut Context) -> Activity {
    match activity {
        Activity::AwaitingGuidance { .. } => {
            if !context.record.told_to_wait {
                context.record.told_to_wait = true;
                context.speak(spoken_text::still_looking(context.spoken_language()));
            }
            activity
        }
        Activity::Hiding { .. }
        | Activity::Settling(_)
        | Activity::WaitingToLook { .. }
        | Activity::Idle
        | Activity::Listening(_)
        | Activity::Transcribing(_)
        | Activity::NotHeard
        | Activity::ClickStep(_)
        | Activity::ManualStep { .. }
        | Activity::Indication(_)
        | Activity::Done { .. }
        | Activity::CannotHelp
        | Activity::RemoteSupportSession(_)
        | Activity::HelperCall(_)
        | Activity::MissedCall { .. }
        | Activity::UpdateOffer
        | Activity::Problem { .. } => activity,
    }
}
