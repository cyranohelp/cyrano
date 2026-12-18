use libcrux_ml_kem::ENCAPS_SEED_SIZE;
use libcrux_ml_kem::mlkem768::{MlKem768PublicKey, portable};

use crate::pairing::cpace;
use crate::pairing::pairing_keys::{CHANNEL_IDENTIFIER, PairingKeys};
use crate::pairing::pairing_payload::{CIPHERTEXT_SIZE, PairingPayload};
use crate::pairing::pairing_transcript::PairingTranscript;
use crate::random_bytes::random_bytes;
use crate::{PairingCode, PairingError, SupportAppPairingStep};

/// The support app's side of pairing, once it joined the nameplate of the
/// pairing code that the helper typed: CPace's responder and ML-KEM's
/// encapsulator, it turns each payload of the desktop app into the next step,
/// until the support key arrives.
pub struct SupportAppPairing {
    pairing_code: PairingCode,
    state: State,
}

enum State {
    AwaitingStart,
    AwaitingKey(PairingKeys),
    /// Received or failed: no payload is expected.
    Ended,
}

impl SupportAppPairing {
    /// Pairs with the desktop app that shows `pairing_code`.
    pub fn new(pairing_code: PairingCode) -> Self {
        Self { pairing_code, state: State::AwaitingStart }
    }

    /// Takes the desktop app's next payload. Any error ends the pairing: the
    /// support app closes the nameplate.
    pub fn receive(&mut self, payload: &str) -> Result<SupportAppPairingStep, PairingError> {
        let state = std::mem::replace(&mut self.state, State::Ended);
        let (next_state, step) = self.advance(state, PairingPayload::from_json(payload)?)?;
        self.state = next_state;
        Ok(step)
    }

    fn advance(&self, state: State, payload: PairingPayload) -> Result<(State, SupportAppPairingStep), PairingError> {
        match (state, payload) {
            (
                State::AwaitingStart,
                PairingPayload::Start { session_id, share: desktop_app_share, encapsulation_key },
            ) => {
                let generator =
                    cpace::calculate_generator(self.pairing_code.password(), CHANNEL_IDENTIFIER, &session_id);
                let scalar = cpace::sample_scalar();
                let share = cpace::scalar_mult(&scalar, &generator);
                // An encapsulation key that fails FIPS 203's modulus check
                // was changed on the way, and fails as a share that does not
                // decode does. libcrux calls it a public key, and leaves the
                // check to its caller.
                let ml_kem_encapsulation_key = MlKem768PublicKey::from(encapsulation_key);
                if !portable::validate_public_key(&ml_kem_encapsulation_key) {
                    return Err(PairingError::WrongPairingCode);
                }
                let (ciphertext, ml_kem_shared_key) =
                    portable::encapsulate(&ml_kem_encapsulation_key, random_bytes::<ENCAPS_SEED_SIZE>());
                let ciphertext: [u8; CIPHERTEXT_SIZE] = ciphertext.into();
                let pairing_transcript = PairingTranscript {
                    session_id: &session_id,
                    desktop_app_share: &desktop_app_share,
                    support_app_share: &share,
                    encapsulation_key: &encapsulation_key,
                    ciphertext: &ciphertext,
                };
                let pairing_keys =
                    PairingKeys::derive(&scalar, &desktop_app_share, &pairing_transcript, &ml_kem_shared_key)
                        .ok_or(PairingError::WrongPairingCode)?;
                let payload = PairingPayload::Share { share, ciphertext }.to_json();
                Ok((State::AwaitingKey(pairing_keys), SupportAppPairingStep::Send(payload)))
            }
            (State::AwaitingKey(pairing_keys), PairingPayload::Key { sealed_box }) => {
                let (support_key, user_name, user_photo) = pairing_keys.open_support_key(&sealed_box)?;
                let received_payload = PairingPayload::Received { sealed_box: pairing_keys.seal_received() }.to_json();
                Ok((
                    State::Ended,
                    SupportAppPairingStep::KeyReceived { support_key, user_name, user_photo, received_payload },
                ))
            }
            (
                State::AwaitingStart | State::AwaitingKey(_) | State::Ended,
                PairingPayload::Start { .. }
                | PairingPayload::Share { .. }
                | PairingPayload::Key { .. }
                | PairingPayload::Received { .. },
            ) => Err(PairingError::UnexpectedStep),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DesktopAppPairing, DesktopAppPairingStep, Nameplate, SupportKey, UserName, UserPhoto};

    fn sent_payload(step: SupportAppPairingStep) -> String {
        match step {
            SupportAppPairingStep::Send(payload) => payload,
            SupportAppPairingStep::KeyReceived { .. } => {
                panic!("the support app received a key before sending its share")
            }
        }
    }

    fn key_payload(step: DesktopAppPairingStep) -> String {
        match step {
            DesktopAppPairingStep::Send(payload) => payload,
            DesktopAppPairingStep::KeyReceived => {
                panic!("the support app received the key before the desktop app sent it")
            }
        }
    }

    /// Another code than `pairing_code`, on the same nameplate.
    fn wrong_code(pairing_code: PairingCode) -> PairingCode {
        let wrong_text = if pairing_code.to_string() == "012 000 000" { "012 000 001" } else { "012 000 000" };
        PairingCode::parse(wrong_text).unwrap()
    }

    #[test]
    fn the_support_app_receives_the_support_key_once_the_codes_match() {
        // Setup SUT
        let support_key = SupportKey::generate();
        let mut desktop_app_pairing = DesktopAppPairing::new(
            Nameplate::new(12).unwrap(),
            support_key.clone(),
            UserName::parse("Goda").unwrap(),
            None,
        );
        let mut support_app_pairing = SupportAppPairing::new(desktop_app_pairing.pairing_code());
        let share_payload = sent_payload(support_app_pairing.receive(&desktop_app_pairing.start_payload()).unwrap());
        let key_payload = key_payload(desktop_app_pairing.receive(&share_payload).unwrap());

        // Exercise
        let step = support_app_pairing.receive(&key_payload).unwrap();

        // Verify
        assert!(
            matches!(step, SupportAppPairingStep::KeyReceived { support_key: received, .. } if received == support_key)
        );
    }

    #[test]
    fn the_support_app_receives_the_name_of_the_user_with_the_key() {
        // Setup SUT
        let user_name = UserName::parse("Goda").unwrap();
        let mut desktop_app_pairing =
            DesktopAppPairing::new(Nameplate::new(12).unwrap(), SupportKey::generate(), user_name.clone(), None);
        let mut support_app_pairing = SupportAppPairing::new(desktop_app_pairing.pairing_code());
        let share_payload = sent_payload(support_app_pairing.receive(&desktop_app_pairing.start_payload()).unwrap());
        let key_payload = key_payload(desktop_app_pairing.receive(&share_payload).unwrap());

        // Exercise
        let step = support_app_pairing.receive(&key_payload).unwrap();

        // Verify
        assert!(
            matches!(step, SupportAppPairingStep::KeyReceived { user_name: received, .. } if received == user_name)
        );
    }

    #[test]
    fn the_support_app_receives_the_users_photo_with_the_key() {
        // Setup SUT
        let mut jpeg = vec![0xFF, 0xD8];
        jpeg.resize(UserPhoto::MAXIMUM_LENGTH, 0x5A);
        let user_photo = UserPhoto::parse(jpeg).unwrap();
        let mut desktop_app_pairing = DesktopAppPairing::new(
            Nameplate::new(12).unwrap(),
            SupportKey::generate(),
            UserName::parse("Goda").unwrap(),
            Some(user_photo.clone()),
        );
        let mut support_app_pairing = SupportAppPairing::new(desktop_app_pairing.pairing_code());
        let share_payload = sent_payload(support_app_pairing.receive(&desktop_app_pairing.start_payload()).unwrap());
        let key_payload = key_payload(desktop_app_pairing.receive(&share_payload).unwrap());

        // Exercise
        let step = support_app_pairing.receive(&key_payload).unwrap();

        // Verify
        assert!(
            matches!(step, SupportAppPairingStep::KeyReceived { user_photo: received, .. } if received == Some(user_photo))
        );
    }

    #[test]
    fn the_support_app_receives_no_photo_from_a_user_without_one() {
        // Setup SUT
        let mut desktop_app_pairing = DesktopAppPairing::new(
            Nameplate::new(12).unwrap(),
            SupportKey::generate(),
            UserName::parse("Goda").unwrap(),
            None,
        );
        let mut support_app_pairing = SupportAppPairing::new(desktop_app_pairing.pairing_code());
        let share_payload = sent_payload(support_app_pairing.receive(&desktop_app_pairing.start_payload()).unwrap());
        let key_payload = key_payload(desktop_app_pairing.receive(&share_payload).unwrap());

        // Exercise
        let step = support_app_pairing.receive(&key_payload).unwrap();

        // Verify
        assert!(matches!(step, SupportAppPairingStep::KeyReceived { user_photo: None, .. }));
    }

    #[test]
    fn the_support_app_answers_the_start_with_its_share() {
        // Setup SUT
        let desktop_app_pairing = DesktopAppPairing::new(
            Nameplate::new(12).unwrap(),
            SupportKey::generate(),
            UserName::parse("Goda").unwrap(),
            None,
        );
        let mut support_app_pairing = SupportAppPairing::new(desktop_app_pairing.pairing_code());

        // Exercise
        let step = support_app_pairing.receive(&desktop_app_pairing.start_payload()).unwrap();

        // Verify
        assert!(
            matches!(step, SupportAppPairingStep::Send(payload) if payload.starts_with(r#"{"step":"share","share":""#))
        );
    }

    #[test]
    fn a_wrong_code_fails_to_open_the_key_box() {
        // Setup SUT
        let mut desktop_app_pairing = DesktopAppPairing::new(
            Nameplate::new(12).unwrap(),
            SupportKey::generate(),
            UserName::parse("Goda").unwrap(),
            None,
        );
        let mut support_app_pairing = SupportAppPairing::new(wrong_code(desktop_app_pairing.pairing_code()));
        let share_payload = sent_payload(support_app_pairing.receive(&desktop_app_pairing.start_payload()).unwrap());
        let key_payload = key_payload(desktop_app_pairing.receive(&share_payload).unwrap());

        // Exercise
        let result = support_app_pairing.receive(&key_payload);

        // Verify
        assert_eq!(result, Err(PairingError::WrongPairingCode));
    }

    #[test]
    fn a_key_box_before_the_start_ends_the_pairing() {
        // Setup SUT
        let mut support_app_pairing = SupportAppPairing::new(PairingCode::parse("012000000").unwrap());

        // Exercise
        let result = support_app_pairing.receive(r#"{"step":"key","box":"AQ"}"#);

        // Verify
        assert_eq!(result, Err(PairingError::UnexpectedStep));
    }

    #[test]
    fn a_start_with_a_share_that_does_not_decode_fails_as_a_wrong_code() {
        // Setup SUT
        let mut support_app_pairing = SupportAppPairing::new(PairingCode::parse("012000000").unwrap());

        // Exercise
        let result = support_app_pairing.receive(&format!(
            r#"{{"step":"start","sessionId":"AAAAAAAAAAAAAAAAAAAAAA","share":"__________________________________________8","encapsulationKey":"{}"}}"#,
            crate::base64url::encode(&[0; 1184])
        ));

        // Verify
        assert_eq!(result, Err(PairingError::WrongPairingCode));
    }

    #[test]
    fn a_start_with_an_encapsulation_key_that_fails_its_check_fails_as_a_wrong_code() {
        // Setup SUT
        let mut support_app_pairing = SupportAppPairing::new(PairingCode::parse("012000000").unwrap());
        let desktop_app_pairing = DesktopAppPairing::new(
            Nameplate::new(12).unwrap(),
            SupportKey::generate(),
            UserName::parse("Goda").unwrap(),
            None,
        );

        // Exercise
        // Every coefficient 4095, above ML-KEM's modulus.
        let start_payload = with_field_bytes(&desktop_app_pairing.start_payload(), "encapsulationKey", &[0xff; 1184]);
        let result = support_app_pairing.receive(&start_payload);

        // Verify
        assert_eq!(result, Err(PairingError::WrongPairingCode));
    }

    #[test]
    fn a_changed_encapsulation_key_fails_to_open_the_key_box() {
        // Setup SUT
        let mut desktop_app_pairing = DesktopAppPairing::new(
            Nameplate::new(12).unwrap(),
            SupportKey::generate(),
            UserName::parse("Goda").unwrap(),
            None,
        );
        let mut support_app_pairing = SupportAppPairing::new(desktop_app_pairing.pairing_code());

        // Exercise
        // The key's last 32 bytes are the seed of its matrix, which passes
        // FIPS 203's check whatever its value.
        let mut encapsulation_key = field_bytes(&desktop_app_pairing.start_payload(), "encapsulationKey");
        encapsulation_key[1183] ^= 1;
        let start_payload =
            with_field_bytes(&desktop_app_pairing.start_payload(), "encapsulationKey", &encapsulation_key);
        let share_payload = sent_payload(support_app_pairing.receive(&start_payload).unwrap());
        let key_payload = key_payload(desktop_app_pairing.receive(&share_payload).unwrap());
        let result = support_app_pairing.receive(&key_payload);

        // Verify
        assert_eq!(result, Err(PairingError::WrongPairingCode));
    }

    #[test]
    fn a_changed_ciphertext_fails_to_open_the_key_box() {
        // Setup SUT
        let mut desktop_app_pairing = DesktopAppPairing::new(
            Nameplate::new(12).unwrap(),
            SupportKey::generate(),
            UserName::parse("Goda").unwrap(),
            None,
        );
        let mut support_app_pairing = SupportAppPairing::new(desktop_app_pairing.pairing_code());
        let share_payload = sent_payload(support_app_pairing.receive(&desktop_app_pairing.start_payload()).unwrap());

        // Exercise
        let mut ciphertext = field_bytes(&share_payload, "ciphertext");
        ciphertext[0] ^= 1;
        let key_payload = key_payload(
            desktop_app_pairing.receive(&with_field_bytes(&share_payload, "ciphertext", &ciphertext)).unwrap(),
        );
        let result = support_app_pairing.receive(&key_payload);

        // Verify
        assert_eq!(result, Err(PairingError::WrongPairingCode));
    }

    /// The bytes of the field `field` of `payload`.
    fn field_bytes(payload: &str, field: &str) -> Vec<u8> {
        let payload_json: serde_json::Value = serde_json::from_str(payload).unwrap();
        crate::base64url::decode(payload_json[field].as_str().unwrap()).unwrap()
    }

    /// `payload` with `bytes` in its field `field`, as someone on the way
    /// could send it.
    fn with_field_bytes(payload: &str, field: &str, bytes: &[u8]) -> String {
        let mut payload_json: serde_json::Value = serde_json::from_str(payload).unwrap();
        payload_json[field] = crate::base64url::encode(bytes).into();
        payload_json.to_string()
    }
}
