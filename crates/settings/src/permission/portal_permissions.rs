use crate::{BoundTriggers, ScreenSharing};

/// Under Wayland, the permissions that the desktop asks the user for in its
/// own dialogs, through the desktop portal: the shortcut, in GNOME's "Add
/// Keyboard Shortcuts", and the screen, in its "Share Screen". The setup
/// wizard brings them up on purpose, while someone is there to explain them,
/// and the desktop portal keeps the answers under the desktop app's app ID,
/// for the desktop app, which then asks nothing. The entrypoint implements it
/// under Wayland; elsewhere the wizard leaves its page out. Each call waits
/// for the user's answer, for at most the portal's bound.
pub trait PortalPermissions: Send + Sync {
    /// Binds the shortcut as the desktop app binds it at its start, the
    /// first time through GNOME's dialog, and lets it go: the trigger that
    /// GNOME bound it to, or none, as when the user cancelled it.
    fn bind_shortcut(&self) -> Option<BoundTriggers>;

    /// Casts the primary display once, as the desktop app casts it, the first
    /// time through GNOME's dialog, which keeps the user's choice for it.
    fn share_screen(&self) -> ScreenSharing;
}
