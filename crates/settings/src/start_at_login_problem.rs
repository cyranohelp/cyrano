/// Why the system did not change start at login.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StartAtLoginProblem {
    /// On Linux, no autostart entry, the package's or the user's own, runs
    /// the desktop app, so none can be switched on.
    NoAutostartEntry,
    /// On Windows, the run key holds no value that runs the desktop app,
    /// which only its setup program writes, so none can be switched on.
    NoRunValue,
    /// On macOS, the user switched the login item off in System Settings,
    /// where only they can switch it on again, and which has just opened.
    RequiresSystemApproval,
    /// The system refused, with its own message.
    Other(String),
}
