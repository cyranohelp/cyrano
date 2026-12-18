use std::fmt;

/// Why a room message did not open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RoomMessageOpenError {
    /// It is not a room message of version 1 that the other side sealed with
    /// this room's signaling key, or it was altered.
    CannotDecrypt,
    /// Its content is not one that the protocol defines.
    InvalidContent(String),
}

impl fmt::Display for RoomMessageOpenError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CannotDecrypt => formatter.write_str("the room message does not open with this room's key"),
            Self::InvalidContent(reason) => write!(formatter, "the room message's content is invalid: {reason}"),
        }
    }
}

impl std::error::Error for RoomMessageOpenError {}
