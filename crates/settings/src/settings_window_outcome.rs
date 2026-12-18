/// How the settings window ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsWindowOutcome {
    /// The user closed it.
    Closed,
    /// The user asked for the desktop app to restart, as a grant of screen
    /// recording needs, and for the window to open again on the permissions
    /// page.
    RestartRequested,
}
