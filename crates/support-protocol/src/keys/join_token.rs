use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use sha2::{Digest, Sha256};

use crate::{RoomId, base64url};

/// The 32 bytes that let a connection of the relay server into the room of a
/// support key, which HKDF derives from it: see [`crate::RoomKeys`]. It can
/// neither read nor write a room message. It travels in base64url.
#[derive(Clone, PartialEq, Eq)]
pub struct JoinToken([u8; 32]);

impl JoinToken {
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// The token in base64url, as `joinRoom` carries it.
    pub fn to_text(&self) -> String {
        base64url::encode(&self.0)
    }

    /// The room that the token joins: its SHA-256, which is all that the
    /// relay server keeps.
    pub fn room_id(&self) -> RoomId {
        RoomId::from_bytes(Sha256::digest(self.0).into())
    }
}

/// Never prints the token, which would end up in logs.
impl fmt::Debug for JoinToken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("JoinToken(..)")
    }
}

impl Serialize for JoinToken {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        base64url::serialize(&self.0, serializer)
    }
}

impl<'de> Deserialize<'de> for JoinToken {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        base64url::deserialize_array(deserializer).map(Self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_room_id_is_the_sha_256_of_the_token() {
        // Setup SUT
        let join_token = JoinToken::from_bytes([0; 32]);

        // Exercise
        let room_id = join_token.room_id();

        // Verify
        assert_eq!(room_id.to_string(), "Zmh6rfhivXdsj8GLjp-OIAiXFIVu4jOzkCpZHQ1fKSU");
    }

    #[test]
    fn a_join_token_survives_its_json() {
        // Setup SUT
        let join_token = JoinToken::from_bytes([7; 32]);

        // Exercise
        let json = serde_json::to_string(&join_token).unwrap();

        // Verify
        assert_eq!(serde_json::from_str::<JoinToken>(&json).unwrap(), join_token);
    }
}
