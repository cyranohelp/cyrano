/// What the user answered in GNOME's "Share Screen" dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScreenSharing {
    /// The primary display, which the desktop app covers, is shared.
    Shared,
    /// Nothing is shared: the user cancelled the dialog, or the cast failed
    /// otherwise, which the user can only try again too.
    NotShared,
    /// Another display than the primary one is shared, which the desktop app
    /// cannot guide on.
    OtherScreenShared,
}
