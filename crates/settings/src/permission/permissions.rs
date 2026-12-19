use crate::{MicrophonePermission, MicrophoneTest};

/// The permissions that the desktop app needs from the system, as the window's
/// permissions page shows and gets them. The entrypoint implements it on the
/// systems that have permissions; on the others the page is left out. Every
/// such system has one for the microphone; only some ask one to record the
/// screen.
pub trait Permissions: Send + Sync {
    fn microphone(&self) -> MicrophonePermission;

    /// Asks the system for the microphone, which shows its own dialog the
    /// first time, and returns once the user has answered.
    fn request_microphone(&self) -> MicrophonePermission;

    /// Starts recording, to show the microphone's loudness while the user
    /// tries it.
    fn start_microphone_test(&self) -> Result<Box<dyn MicrophoneTest>, String>;

    /// Whether the desktop app may record the screen, or `None` on a system
    /// that asks no permission for it, as Windows, whose pages then leave it
    /// out. The system tells a process only once: a grant made since it
    /// started counts only after a restart.
    fn screen_recording(&self) -> Option<bool>;

    /// Opens the system's settings where the user grants the microphone.
    fn open_microphone_settings(&self);

    /// Asks the system for screen recording, which shows its own prompt the
    /// first time and lists Cyrano among the applications to switch on. Only
    /// called where `screen_recording` is `Some`, as the next one.
    fn request_screen_recording(&self);

    /// Opens the system's settings where the user grants screen recording.
    fn open_screen_recording_settings(&self);
}
