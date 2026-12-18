use crate::StartAtLoginProblem;

/// Whether the system starts the desktop app when the user logs in, which the
/// preferences page shows and changes. The system holds it, not the
/// configuration, so that the page shows a change that the user made in the
/// system's own settings. The entrypoint implements it for each system.
pub trait StartAtLogin: Send + Sync {
    /// Whether the system starts the desktop app at the next login, or why it
    /// could not tell.
    fn is_enabled(&self) -> Result<bool, String>;

    /// Has the system start the desktop app at login, or stop starting it.
    fn set_enabled(&self, enabled: bool) -> Result<(), StartAtLoginProblem>;
}
