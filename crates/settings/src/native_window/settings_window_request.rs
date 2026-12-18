/// What the desktop app that opened the settings window asks of it while it
/// is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsWindowRequest {
    /// The user opened the settings again: the window comes to the front,
    /// unminimised and focused.
    BringToFront,
    /// The desktop app has ended, as when the user quits it from the tray
    /// menu: the window closes, with what it has not saved.
    Close,
}
