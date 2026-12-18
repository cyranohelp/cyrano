use std::fmt;

use crate::base64url;

/// The identifier of a room on the relay server: the SHA-256 of its join
/// token, which only the relay server needs. It shows in base64url.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct RoomId([u8; 32]);

impl RoomId {
    pub(crate) fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// Parses the base64url text of 32 bytes, as [`RoomId`] shows.
    pub fn from_text(text: &str) -> Option<Self> {
        base64url::decode_array(text).map(Self)
    }
}

impl fmt::Display for RoomId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&base64url::encode(&self.0))
    }
}

impl fmt::Debug for RoomId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "RoomId({self})")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsing_gives_back_the_room_id() {
        // Setup SUT
        let room_id = RoomId::from_bytes([9; 32]);

        // Exercise
        let parsed = RoomId::from_text(&room_id.to_string());

        // Verify
        assert_eq!(parsed, Some(room_id));
    }
}
