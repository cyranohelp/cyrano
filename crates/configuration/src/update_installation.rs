use serde::{Deserialize, Serialize};

/// On macOS, how the desktop app installs a newer release that Sparkle
/// finds: by itself, or once the user says yes. On Linux, apt installs it,
/// whatever this says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub enum UpdateInstallation {
    /// Installed while the desktop app is idle, without asking.
    #[default]
    #[serde(rename = "automatic")]
    Automatic,
    /// Offered in the panel while the desktop app is idle, and installed
    /// only once the user says yes there or in the tray menu.
    #[serde(rename = "ask")]
    Ask,
}

impl UpdateInstallation {
    pub const ALL: [UpdateInstallation; 2] = [UpdateInstallation::Automatic, UpdateInstallation::Ask];
}
