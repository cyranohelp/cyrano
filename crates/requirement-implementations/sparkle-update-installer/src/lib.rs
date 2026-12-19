//! On macOS, Sparkle's updater, which installs each newer release of the
//! desktop app while it is idle, without showing anything: by itself, or
//! once the user says yes in the panel or the tray menu, as the
//! configuration asks. The update installer is the requirement through which
//! the AI support session offers the update that waits for that yes.

#[cfg(target_os = "macos")]
mod held_update;
#[cfg(target_os = "macos")]
mod silent_user_driver;
#[cfg(target_os = "macos")]
mod sparkle_update_installer;
#[cfg(target_os = "macos")]
mod start_automatic_updates;
#[cfg(target_os = "macos")]
mod update_approval;
#[cfg(target_os = "macos")]
mod updater_delegate;
#[cfg(target_os = "macos")]
mod user_update_choice;

#[cfg(target_os = "macos")]
pub use sparkle_update_installer::SparkleUpdateInstaller;
#[cfg(target_os = "macos")]
pub use start_automatic_updates::start_automatic_updates;
