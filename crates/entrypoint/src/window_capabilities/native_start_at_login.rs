//! Start at login on the system the desktop app runs on, which the settings
//! window shows and changes.

use std::path::Path;
use std::sync::Arc;

use cyrano_settings::StartAtLogin;

#[cfg(target_os = "macos")]
pub(crate) fn native_start_at_login(_home: &Path) -> Arc<dyn StartAtLogin> {
    Arc::new(crate::window_capabilities::macos_start_at_login::MacosStartAtLogin)
}

/// The current user's run key, which the setup program writes.
#[cfg(target_os = "windows")]
pub(crate) fn native_start_at_login(_home: &Path) -> Arc<dyn StartAtLogin> {
    Arc::new(crate::window_capabilities::windows_start_at_login::WindowsStartAtLogin::of_current_user())
}

/// `home` is the user's, whose configuration directory holds their own
/// autostart entry.
#[cfg(target_os = "linux")]
pub(crate) fn native_start_at_login(home: &Path) -> Arc<dyn StartAtLogin> {
    Arc::new(crate::window_capabilities::xdg_start_at_login::XdgStartAtLogin::of_environment(home))
}
