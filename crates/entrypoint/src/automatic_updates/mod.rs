//! On macOS, Sparkle's updater, which installs each newer release of the
//! desktop app while it is idle, without showing anything.

mod silent_user_driver;
pub(crate) mod start_automatic_updates;
mod user_update_choice;
