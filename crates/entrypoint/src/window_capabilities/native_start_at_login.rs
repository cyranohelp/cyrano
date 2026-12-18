//! Start at login on the system the desktop app runs on, which the settings
//! window shows and changes.

use std::path::Path;
use std::sync::Arc;

use cyrano_settings::StartAtLogin;

#[cfg(target_os = "macos")]
pub(crate) fn native_start_at_login(_home: &Path) -> Arc<dyn StartAtLogin> {
    Arc::new(crate::window_capabilities::macos_start_at_login::MacosStartAtLogin)
}

/// `home` is the user's, whose configuration directory holds their own
/// autostart entry.
#[cfg(target_os = "linux")]
pub(crate) fn native_start_at_login(home: &Path) -> Arc<dyn StartAtLogin> {
    Arc::new(crate::window_capabilities::xdg_start_at_login::XdgStartAtLogin::of_environment(home))
}
