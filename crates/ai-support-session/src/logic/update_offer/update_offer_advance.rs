use crate::logic::{Activity, Context};

/// Whether the idle panel offers the waiting update: one waits for the
/// user's yes, and they have not left it for later within the last day.
pub(crate) fn offers_update(context: &Context) -> bool {
    let update_waiting = context
        .requirements
        .update_installer
        .as_ref()
        .is_some_and(|update_installer| update_installer.has_waiting_update());
    let postponed = context
        .update_offer_hidden_until
        .is_some_and(|update_offer_hidden_until| context.now() < update_offer_hidden_until);
    update_waiting && !postponed
}

/// Keeps offering the update while it waits: one that no longer does, as
/// Sparkle gave it up, closes the panel.
pub(crate) fn advance(context: &mut Context) -> Activity {
    if offers_update(context) { Activity::UpdateOffer } else { Activity::Idle }
}
