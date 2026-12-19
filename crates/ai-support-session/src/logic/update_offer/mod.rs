//! The panel's offer of the update that waits for the user's yes, and the
//! commands that answer it.

mod update_offer_advance;
mod update_offer_commands;

pub(crate) use update_offer_advance::{advance, offers_update};
