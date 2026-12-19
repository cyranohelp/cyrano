use crate::logic::timing::UPDATE_POSTPONED_FOR;
use crate::logic::{Activity, Context};

impl Activity {
    /// Installs the waiting update, from the panel that offers it or from the
    /// tray menu, whatever the activity: it installs once the desktop app is
    /// idle. The offer closes.
    pub(crate) fn install_update(self, context: &mut Context) -> Activity {
        if let Some(update_installer) = &context.requirements.update_installer
            && update_installer.has_waiting_update()
        {
            update_installer.install();
            context.update_offer_hidden_until = None;
        }
        match self {
            Activity::UpdateOffer => Activity::Idle,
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
            | Activity::HelperCall(_)
            | Activity::MissedCall { .. }
            | Activity::Problem { .. }) => other_activity,
        }
    }

    /// Leaves the update that the panel offers for later: the panel offers
    /// it again a day later, and the update keeps waiting meanwhile, which
    /// the tray menu installs.
    pub(crate) fn postpone_update(self, context: &mut Context) -> Activity {
        match self {
            Activity::UpdateOffer => {
                context.update_offer_hidden_until = Some(context.now() + UPDATE_POSTPONED_FOR);
                Activity::Idle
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
            | Activity::RemoteSupportSession(_)
            | Activity::HelperCall(_)
            | Activity::MissedCall { .. }
            | Activity::Problem { .. }) => other_activity,
        }
    }
}
