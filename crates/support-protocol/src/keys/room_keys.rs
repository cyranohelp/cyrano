use std::fmt;

use chacha20poly1305::{KeyInit, XChaCha20Poly1305};

use crate::hkdf_sha256::hkdf_sha256;
use crate::{JoinToken, RoomId, SupportKey};

const JOIN_TOKEN_INFO: &[u8] = b"cyrano support v1 join";
const SIGNALING_KEY_INFO: &[u8] = b"cyrano support v1 signaling";

/// What both sides of a support key derive from it with HKDF-SHA256: the
/// join token of their room, and the signaling key, XChaCha20-Poly1305's,
/// which seals and opens its room messages: see [`crate::RoomMessage`].
#[derive(Clone)]
pub struct RoomKeys {
    join_token: JoinToken,
    signaling_cipher: XChaCha20Poly1305,
}

impl RoomKeys {
    pub fn derive(support_key: &SupportKey) -> Self {
        let join_token = JoinToken::from_bytes(hkdf_sha256(support_key.as_bytes(), JOIN_TOKEN_INFO));
        let signaling_key: [u8; 32] = hkdf_sha256(support_key.as_bytes(), SIGNALING_KEY_INFO);
        Self { join_token, signaling_cipher: XChaCha20Poly1305::new(&signaling_key.into()) }
    }

    pub fn join_token(&self) -> &JoinToken {
        &self.join_token
    }

    pub(crate) fn room_id(&self) -> RoomId {
        self.join_token.room_id()
    }

    pub(crate) fn signaling_cipher(&self) -> &XChaCha20Poly1305 {
        &self.signaling_cipher
    }
}

/// Never prints the keys, which would end up in logs.
impl fmt::Debug for RoomKeys {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "RoomKeys({:?})", self.room_id())
    }
}

#[cfg(test)]
mod tests {
    use chacha20poly1305::aead::Aead;
    use chacha20poly1305::{XChaCha20Poly1305, XNonce};

    use super::*;

    fn hex(text: &str) -> Vec<u8> {
        (0..text.len()).step_by(2).map(|index| u8::from_str_radix(&text[index..index + 2], 16).unwrap()).collect()
    }

    #[test]
    fn the_join_token_is_hkdf_of_the_support_key_with_its_info() {
        // Exercise
        let room_keys = RoomKeys::derive(&SupportKey::from_bytes([0; 32]));

        // Verify
        assert_eq!(
            room_keys.join_token().as_bytes().to_vec(),
            hex("fe471f8e94ce971614ac447a2c795a6da30ac622c91a94f1192f0f62224ace6e")
        );
    }

    #[test]
    fn the_signaling_key_is_hkdf_of_the_support_key_with_its_info() {
        // Setup SUT
        let room_keys = RoomKeys::derive(&SupportKey::from_bytes([0; 32]));
        let signaling_key: [u8; 32] =
            hex("09a358fc908f941b36c64bb2d7eba0bb1ddb8a1dae54505a0fb6363bb10788de").try_into().unwrap();
        let expected_cipher = XChaCha20Poly1305::new(&signaling_key.into());

        // Exercise
        let ciphertext = room_keys.signaling_cipher().encrypt(&XNonce::default(), b"here".as_slice()).unwrap();

        // Verify
        assert_eq!(expected_cipher.decrypt(&XNonce::default(), ciphertext.as_slice()).unwrap(), b"here");
    }

    #[test]
    fn both_sides_of_a_support_key_derive_the_same_room() {
        // Setup SUT
        let support_key = SupportKey::generate();

        // Exercise
        let desktop_app_room_keys = RoomKeys::derive(&support_key);
        let support_app_room_keys = RoomKeys::derive(&SupportKey::from_text(&support_key.to_text()).unwrap());

        // Verify
        assert_eq!(desktop_app_room_keys.room_id(), support_app_room_keys.room_id());
    }

    #[test]
    fn two_support_keys_have_different_rooms() {
        // Exercise and verify
        assert_ne!(
            RoomKeys::derive(&SupportKey::generate()).room_id(),
            RoomKeys::derive(&SupportKey::generate()).room_id()
        );
    }
}
