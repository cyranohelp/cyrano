/// Whether the desktop app may use the microphone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MicrophonePermission {
    Granted,
    /// The user refused it, or a policy does: only the system's settings
    /// can grant it now.
    Denied,
    /// Not asked yet: asking shows the system's dialog.
    NotAsked,
}
