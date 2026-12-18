/// How a screen cast shows the pointer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CursorMode {
    /// Left out, as the screen capturers of X11 and macOS leave it out of
    /// the screenshots.
    Hidden,
    /// Drawn into the frames, as the helper sees the screen in a remote
    /// support session.
    Embedded,
}

impl CursorMode {
    /// The value of `cursor_mode` in the portal's `SelectSources`.
    pub(crate) fn portal_value(self) -> u32 {
        match self {
            CursorMode::Hidden => 1,
            CursorMode::Embedded => 2,
        }
    }
}
