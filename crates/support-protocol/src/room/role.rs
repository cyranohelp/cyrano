/// Which side seals a room message, which its associated data names: each
/// side opens only the other's, so that a message cannot come back to its
/// sender as the other side's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// The user's desktop app.
    DesktopApp,
    /// A helper's support app.
    SupportApp,
}

impl Role {
    /// The role's byte, at the end of a room message's associated data.
    pub(crate) fn byte(self) -> u8 {
        match self {
            Self::DesktopApp => 0x01,
            Self::SupportApp => 0x02,
        }
    }

    /// The role of the other side.
    pub(crate) fn other(self) -> Self {
        match self {
            Self::DesktopApp => Self::SupportApp,
            Self::SupportApp => Self::DesktopApp,
        }
    }
}
