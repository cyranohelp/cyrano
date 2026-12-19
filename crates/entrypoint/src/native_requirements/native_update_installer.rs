//! The update installer of the system the desktop app runs on, where it has
//! one.

use cyrano_ai_support_session::UpdateInstaller;
use cyrano_configuration::UpdateInstallation;

/// Sparkle's, which makes each update wait for the user's yes when
/// `update_installation` asks so, and otherwise installs it by itself while
/// the desktop app is idle.
#[cfg(target_os = "macos")]
pub(crate) fn native_update_installer(update_installation: UpdateInstallation) -> Option<Box<dyn UpdateInstaller>> {
    let asks_first = match update_installation {
        UpdateInstallation::Automatic => false,
        UpdateInstallation::Ask => true,
    };
    Some(Box::new(cyrano_sparkle_update_installer::SparkleUpdateInstaller::new(asks_first)))
}

/// None on Windows, for now: the user installs each release from the site,
/// and a desktop app that the server no longer serves says so.
#[cfg(target_os = "windows")]
pub(crate) fn native_update_installer(_update_installation: UpdateInstallation) -> Option<Box<dyn UpdateInstaller>> {
    None
}

/// None on Linux: apt installs the updates, whatever `update_installation`
/// says.
#[cfg(target_os = "linux")]
pub(crate) fn native_update_installer(_update_installation: UpdateInstallation) -> Option<Box<dyn UpdateInstaller>> {
    None
}
