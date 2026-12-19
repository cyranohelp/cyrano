/// On macOS, the desktop app's automatic updates when the configuration asks
/// that each wait for the user's yes: the newer release that Sparkle found,
/// which the panel offers while the desktop app is idle.
pub trait UpdateInstaller: Send {
    /// Whether a newer release waits for the user's yes. It returns at once.
    fn has_waiting_update(&self) -> bool;

    /// The user's yes, or the server's refusal of this desktop app, which
    /// only the update ends: downloads the waiting update, or the next one
    /// found, and installs it, which quits the desktop app and starts the
    /// new one, once the desktop app is idle, and from then on installs
    /// every update without asking, until the desktop app ends. It returns
    /// at once. The user's "Later" tells it nothing: the update keeps
    /// waiting, which the tray menu installs.
    fn install(&self);
}
