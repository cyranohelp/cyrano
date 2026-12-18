use chacha20poly1305::XNonce;
use chacha20poly1305::aead::{Aead, Payload};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::random_bytes::random_bytes;
use crate::{Role, RoomContent, RoomKeys, RoomMessageOpenError, base64url};

const VERSION: u8 = 1;
const NONCE_LENGTH: usize = 24;
const ASSOCIATED_DATA_PREFIX: &[u8] = b"cyrano room v1";

/// A message that only the sides of a room can open, which the relay server
/// passes to the room's other connections: version 1, a random nonce, and
/// the content sealed with XChaCha20-Poly1305, with the signaling key and the
/// associated data `cyrano room v1 ‖ role`, the sender's role. It travels in
/// base64url.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoomMessage(Vec<u8>);

impl RoomMessage {
    /// Seals `room_content` from `sender_role`.
    pub fn seal(room_keys: &RoomKeys, sender_role: Role, room_content: &RoomContent) -> Self {
        let nonce_bytes: [u8; NONCE_LENGTH] = random_bytes();
        let plaintext = room_content.to_json();
        let ciphertext = room_keys
            .signaling_cipher()
            .encrypt(
                &XNonce::from(nonce_bytes),
                Payload { msg: plaintext.as_bytes(), aad: &associated_data(sender_role) },
            )
            // XChaCha20-Poly1305 fails only past 256 GiB.
            .expect("a room message's encryption");
        let mut bytes = Vec::with_capacity(1 + NONCE_LENGTH + ciphertext.len());
        bytes.push(VERSION);
        bytes.extend_from_slice(&nonce_bytes);
        bytes.extend_from_slice(&ciphertext);
        Self(bytes)
    }

    /// Opens a message of the other side than `recipient_role`: one of the
    /// recipient's own role does not open.
    pub fn open(&self, room_keys: &RoomKeys, recipient_role: Role) -> Result<RoomContent, RoomMessageOpenError> {
        let (&version, rest) = self.0.split_first().ok_or(RoomMessageOpenError::CannotDecrypt)?;
        if version != VERSION || rest.len() < NONCE_LENGTH {
            return Err(RoomMessageOpenError::CannotDecrypt);
        }
        let (nonce_bytes, ciphertext) = rest.split_at(NONCE_LENGTH);
        let nonce_bytes: [u8; NONCE_LENGTH] =
            nonce_bytes.try_into().map_err(|_| RoomMessageOpenError::CannotDecrypt)?;
        let plaintext = room_keys
            .signaling_cipher()
            .decrypt(
                &XNonce::from(nonce_bytes),
                Payload { msg: ciphertext, aad: &associated_data(recipient_role.other()) },
            )
            .map_err(|_| RoomMessageOpenError::CannotDecrypt)?;
        let json =
            std::str::from_utf8(&plaintext).map_err(|error| RoomMessageOpenError::InvalidContent(error.to_string()))?;
        RoomContent::from_json(json).map_err(|error| RoomMessageOpenError::InvalidContent(error.to_string()))
    }

    pub fn from_bytes(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    /// The message in base64url, as `send` carries it.
    pub fn to_text(&self) -> String {
        base64url::encode(&self.0)
    }

    /// Parses the base64url of a message, as the relay server passes it.
    pub fn from_text(text: &str) -> Option<Self> {
        base64url::decode(text).map(Self)
    }
}

fn associated_data(sender_role: Role) -> Vec<u8> {
    [ASSOCIATED_DATA_PREFIX, &[sender_role.byte()]].concat()
}

impl Serialize for RoomMessage {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        base64url::serialize(&self.0, serializer)
    }
}

impl<'de> Deserialize<'de> for RoomMessage {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        base64url::deserialize(deserializer).map(Self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{HelperCallId, RemoteSupportSessionId, SupportKey, UserName};

    #[test]
    fn the_support_app_opens_what_the_desktop_app_sealed() {
        // Setup SUT
        let support_key = SupportKey::generate();
        let desktop_app_room_keys = RoomKeys::derive(&support_key);
        let support_app_room_keys = RoomKeys::derive(&support_key);
        let room_content = RoomContent::Open {
            remote_support_session_id: RemoteSupportSessionId::generate(),
            user_name: UserName::parse("Goda").unwrap(),
            user_photo: None,
            helper_call_id: HelperCallId::generate(),
        };

        // Exercise
        let room_message = RoomMessage::seal(&desktop_app_room_keys, Role::DesktopApp, &room_content);

        // Verify
        assert_eq!(room_message.open(&support_app_room_keys, Role::SupportApp), Ok(room_content));
    }

    #[test]
    fn the_desktop_app_opens_what_a_support_app_sealed() {
        // Setup SUT
        let room_keys = RoomKeys::derive(&SupportKey::generate());
        let room_content = RoomContent::Ready { remote_support_session_id: RemoteSupportSessionId::generate() };

        // Exercise
        let room_message = RoomMessage::seal(&room_keys, Role::SupportApp, &room_content);

        // Verify
        assert_eq!(room_message.open(&room_keys, Role::DesktopApp), Ok(room_content));
    }

    #[test]
    fn a_message_of_the_recipients_own_role_does_not_open() {
        // Setup SUT
        let room_keys = RoomKeys::derive(&SupportKey::generate());
        let room_content = RoomContent::End { remote_support_session_id: RemoteSupportSessionId::generate() };

        // Exercise
        let room_message = RoomMessage::seal(&room_keys, Role::DesktopApp, &room_content);

        // Verify
        assert_eq!(room_message.open(&room_keys, Role::DesktopApp), Err(RoomMessageOpenError::CannotDecrypt));
    }

    #[test]
    fn a_message_of_another_support_key_does_not_open() {
        // Setup SUT
        let room_content = RoomContent::End { remote_support_session_id: RemoteSupportSessionId::generate() };
        let room_message =
            RoomMessage::seal(&RoomKeys::derive(&SupportKey::generate()), Role::DesktopApp, &room_content);

        // Exercise
        let opened = room_message.open(&RoomKeys::derive(&SupportKey::generate()), Role::SupportApp);

        // Verify
        assert_eq!(opened, Err(RoomMessageOpenError::CannotDecrypt));
    }

    #[test]
    fn a_tampered_message_does_not_open() {
        // Setup SUT
        let room_keys = RoomKeys::derive(&SupportKey::generate());
        let room_content = RoomContent::End { remote_support_session_id: RemoteSupportSessionId::generate() };
        let mut bytes = RoomMessage::seal(&room_keys, Role::DesktopApp, &room_content).0;

        // Exercise
        let last = bytes.len() - 1;
        bytes[last] ^= 1;

        // Verify
        assert_eq!(RoomMessage(bytes).open(&room_keys, Role::SupportApp), Err(RoomMessageOpenError::CannotDecrypt));
    }

    #[test]
    fn two_seals_of_the_same_content_differ() {
        // Setup SUT
        let room_keys = RoomKeys::derive(&SupportKey::generate());
        let room_content = RoomContent::End { remote_support_session_id: RemoteSupportSessionId::generate() };

        // Exercise and verify
        assert_ne!(
            RoomMessage::seal(&room_keys, Role::DesktopApp, &room_content),
            RoomMessage::seal(&room_keys, Role::DesktopApp, &room_content)
        );
    }

    #[test]
    fn a_room_message_survives_its_json() {
        // Setup SUT
        let room_message = RoomMessage::from_bytes(vec![1, 2, 3]);

        // Exercise
        let json = serde_json::to_string(&room_message).unwrap();

        // Verify
        assert_eq!(serde_json::from_str::<RoomMessage>(&json).unwrap(), room_message);
    }

    #[test]
    fn a_room_message_survives_its_text() {
        // Setup SUT
        let room_message = RoomMessage::from_bytes(vec![1, 2, 3]);

        // Exercise
        let text = room_message.to_text();

        // Verify
        assert_eq!(RoomMessage::from_text(&text), Some(room_message));
    }
}
