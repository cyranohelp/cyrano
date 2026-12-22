/// Whether the desktop app may use the microphone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MicrophonePermission {
    Granted,
    /// The user refused it, or a policy does: only the system's settings
    /// can grant it now.
    Denied,
    /// Not asked yet: asking shows the system's dialog. Never on a system
    /// that asks nothing, as Windows, whose privacy settings let its "desktop
    /// apps", the programs that are not packaged, use the microphone, or not,
    /// before any of them asks.
    NotAsked,
}
