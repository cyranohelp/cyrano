use chacha20poly1305::aead::Aead;
use chacha20poly1305::{ChaCha20Poly1305, KeyInit, Nonce};
use curve25519_dalek::scalar::Scalar;
use serde::{Deserialize, Serialize};

use crate::hkdf_sha256::hkdf_sha256;
use crate::pairing::cpace;
use crate::pairing::pairing_transcript::PairingTranscript;
use crate::{PairingError, SupportKey, UserName, UserPhoto};

pub(crate) const CHANNEL_IDENTIFIER: &[u8] = b"cyrano pairing v3";
const DESKTOP_APP_ASSOCIATED_DATA: &[u8] = b"desktop app";
const SUPPORT_APP_ASSOCIATED_DATA: &[u8] = b"support app";
const DESKTOP_APP_KEY_INFO: &[u8] = b"cyrano pairing v3 desktop app";
const SUPPORT_APP_KEY_INFO: &[u8] = b"cyrano pairing v3 support app";

/// The two keys of a pairing's boxes, which derive from both CPace's
/// intermediate session key and ML-KEM's shared key, and bind the pairing's
/// transcript: the desktop app seals the support key with its own, and the
/// support app its receipt with its own. CPace stops whoever guesses the
/// pairing code while the pairing runs. ML-KEM keeps the support key from
/// whoever records the pairing and later solves its discrete logarithm, with
/// a quantum computer, then tries every code offline.
/// Each key seals one box, so their nonce is zero.
pub(crate) struct PairingKeys {
    desktop_app: ChaCha20Poly1305,
    support_app: ChaCha20Poly1305,
}

/// The plaintext of the desktop app's box.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct KeyBoxContent {
    support_key: String,
    user_name: UserName,
    /// None when the user has no photo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    user_photo: Option<UserPhoto>,
}

/// The plaintext of the support app's box. A field it does not know is ignored:
/// the support app deploys ahead of the released desktop apps, and may add one.
#[derive(Serialize, Deserialize)]
#[serde(tag = "step", rename_all = "camelCase")]
enum ReceivedBoxContent {
    Received,
}

impl PairingKeys {
    /// Runs CPace's last step, for either side, with the desktop app as the
    /// initiator, and combines its intermediate session key with
    /// `ml_kem_shared_key` and the transcript: `None` when the other share
    /// is invalid.
    pub(crate) fn derive(
        own_scalar: &Scalar,
        other_share: &[u8; 32],
        pairing_transcript: &PairingTranscript,
        ml_kem_shared_key: &[u8; 32],
    ) -> Option<Self> {
        let secret_point = cpace::scalar_mult_vfy(own_scalar, other_share)?;
        let intermediate_session_key = cpace::intermediate_session_key(
            pairing_transcript.session_id,
            &secret_point,
            pairing_transcript.desktop_app_share,
            DESKTOP_APP_ASSOCIATED_DATA,
            pairing_transcript.support_app_share,
            SUPPORT_APP_ASSOCIATED_DATA,
        );
        // CPace's transcript is in its intermediate session key already;
        // ML-KEM's messages join it here.
        let input_key_material = cpace::length_value_concatenation(&[
            &intermediate_session_key,
            ml_kem_shared_key,
            pairing_transcript.encapsulation_key,
            pairing_transcript.ciphertext,
        ]);
        let cipher = |info| ChaCha20Poly1305::new(&hkdf_sha256::<32>(&input_key_material, info).into());
        Some(Self { desktop_app: cipher(DESKTOP_APP_KEY_INFO), support_app: cipher(SUPPORT_APP_KEY_INFO) })
    }

    pub(crate) fn seal_support_key(
        &self,
        support_key: &SupportKey,
        user_name: &UserName,
        user_photo: Option<&UserPhoto>,
    ) -> Vec<u8> {
        let content = KeyBoxContent {
            support_key: support_key.to_text(),
            user_name: user_name.clone(),
            user_photo: user_photo.cloned(),
        };
        // A struct of strings serializes to JSON.
        seal(&self.desktop_app, &serde_json::to_vec(&content).expect("a key box as JSON"))
    }

    /// The support key, the user's name and their photo.
    pub(crate) fn open_support_key(
        &self,
        sealed_box: &[u8],
    ) -> Result<(SupportKey, UserName, Option<UserPhoto>), PairingError> {
        let json = open(&self.desktop_app, sealed_box)?;
        let content: KeyBoxContent =
            serde_json::from_slice(&json).map_err(|error| PairingError::InvalidPayload(error.to_string()))?;
        let support_key = SupportKey::from_text(&content.support_key)
            .map_err(|error| PairingError::InvalidPayload(error.to_string()))?;
        Ok((support_key, content.user_name, content.user_photo))
    }

    pub(crate) fn seal_received(&self) -> Vec<u8> {
        // A unit variant serializes to JSON.
        seal(&self.support_app, &serde_json::to_vec(&ReceivedBoxContent::Received).expect("a received box as JSON"))
    }

    pub(crate) fn open_received(&self, sealed_box: &[u8]) -> Result<(), PairingError> {
        let json = open(&self.support_app, sealed_box)?;
        let ReceivedBoxContent::Received =
            serde_json::from_slice(&json).map_err(|error| PairingError::InvalidPayload(error.to_string()))?;
        Ok(())
    }
}

fn seal(cipher: &ChaCha20Poly1305, plaintext: &[u8]) -> Vec<u8> {
    // ChaCha20-Poly1305 fails only past 256 GiB.
    cipher.encrypt(&Nonce::default(), plaintext).expect("a pairing box's encryption")
}

/// A box that does not open was sealed with another key: the two sides'
/// passwords differ.
fn open(cipher: &ChaCha20Poly1305, sealed_box: &[u8]) -> Result<Vec<u8>, PairingError> {
    cipher.decrypt(&Nonce::default(), sealed_box).map_err(|_| PairingError::WrongPairingCode)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_received_box_holds_its_step() {
        // Setup SUT
        let session_id = [1; 16];
        let generator = cpace::calculate_generator(b"123456", CHANNEL_IDENTIFIER, &session_id);
        let desktop_app_scalar = cpace::sample_scalar();
        let support_app_scalar = cpace::sample_scalar();
        let desktop_app_share = cpace::scalar_mult(&desktop_app_scalar, &generator);
        let support_app_share = cpace::scalar_mult(&support_app_scalar, &generator);
        let pairing_transcript = PairingTranscript {
            session_id: &session_id,
            desktop_app_share: &desktop_app_share,
            support_app_share: &support_app_share,
            encapsulation_key: &[2; 1184],
            ciphertext: &[3; 1088],
        };
        let pairing_keys =
            PairingKeys::derive(&support_app_scalar, &desktop_app_share, &pairing_transcript, &[4; 32]).unwrap();

        // Exercise
        let plaintext = open(&pairing_keys.support_app, &pairing_keys.seal_received()).unwrap();

        // Verify
        assert_eq!(plaintext, br#"{"step":"received"}"#);
    }

    #[test]
    fn a_received_box_with_a_field_added_later_opens() {
        // Setup SUT
        let session_id = [1; 16];
        let generator = cpace::calculate_generator(b"123456", CHANNEL_IDENTIFIER, &session_id);
        let desktop_app_scalar = cpace::sample_scalar();
        let support_app_scalar = cpace::sample_scalar();
        let desktop_app_share = cpace::scalar_mult(&desktop_app_scalar, &generator);
        let support_app_share = cpace::scalar_mult(&support_app_scalar, &generator);
        let pairing_transcript = PairingTranscript {
            session_id: &session_id,
            desktop_app_share: &desktop_app_share,
            support_app_share: &support_app_share,
            encapsulation_key: &[2; 1184],
            ciphertext: &[3; 1088],
        };
        let pairing_keys =
            PairingKeys::derive(&desktop_app_scalar, &support_app_share, &pairing_transcript, &[4; 32]).unwrap();

        // Exercise
        let sealed_box = seal(&pairing_keys.support_app, br#"{"step":"received","helperName":"Goda"}"#);
        let result = pairing_keys.open_received(&sealed_box);

        // Verify
        assert!(result.is_ok());
    }

    #[test]
    fn a_key_box_with_a_photo_over_its_limit_is_refused() {
        // Setup SUT
        let session_id = [1; 16];
        let generator = cpace::calculate_generator(b"123456", CHANNEL_IDENTIFIER, &session_id);
        let desktop_app_scalar = cpace::sample_scalar();
        let support_app_scalar = cpace::sample_scalar();
        let desktop_app_share = cpace::scalar_mult(&desktop_app_scalar, &generator);
        let support_app_share = cpace::scalar_mult(&support_app_scalar, &generator);
        let pairing_transcript = PairingTranscript {
            session_id: &session_id,
            desktop_app_share: &desktop_app_share,
            support_app_share: &support_app_share,
            encapsulation_key: &[2; 1184],
            ciphertext: &[3; 1088],
        };
        let pairing_keys =
            PairingKeys::derive(&support_app_scalar, &desktop_app_share, &pairing_transcript, &[4; 32]).unwrap();

        // Exercise
        let user_photo = crate::base64url::encode(&vec![0; UserPhoto::MAXIMUM_LENGTH + 1]);
        let content = format!(
            r#"{{"supportKey":"{}","userName":"Goda","userPhoto":"{user_photo}"}}"#,
            SupportKey::generate().to_text()
        );
        let result = pairing_keys.open_support_key(&seal(&pairing_keys.desktop_app, content.as_bytes()));

        // Verify
        assert!(matches!(result, Err(PairingError::InvalidPayload(_))));
    }
}
