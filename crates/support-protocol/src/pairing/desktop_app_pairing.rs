use curve25519_dalek::scalar::Scalar;
use libcrux_ml_kem::KEY_GENERATION_SEED_SIZE;
use libcrux_ml_kem::mlkem768::{MlKem768PrivateKey, portable};

use crate::pairing::cpace;
use crate::pairing::pairing_keys::{CHANNEL_IDENTIFIER, PairingKeys};
use crate::pairing::pairing_payload::{ENCAPSULATION_KEY_SIZE, PairingPayload};
use crate::pairing::pairing_transcript::PairingTranscript;
use crate::random_bytes::random_bytes;
use crate::{DesktopAppPairingStep, Nameplate, PairingCode, PairingError, SupportKey, UserName, UserPhoto};

/// The desktop app's side of pairing, which gives a support key to a helper:
/// it draws the pairing code on the nameplate that the relay server allocated,
/// as CPace's initiator and ML-KEM's decapsulator, then turns each payload of
/// the support app into the next step.
pub struct DesktopAppPairing {
    pairing_code: PairingCode,
    session_id: [u8; 16],
    scalar: Scalar,
    share: [u8; 32],
    encapsulation_key: [u8; ENCAPSULATION_KEY_SIZE],
    support_key: SupportKey,
    user_name: UserName,
    user_photo: Option<UserPhoto>,
    state: State,
}

enum State {
    /// With ML-KEM's decapsulation key, which libcrux calls a private key:
    /// boxed, as its 2400 bytes would make every state as large.
    AwaitingShare(Box<MlKem768PrivateKey>),
    AwaitingReceived(PairingKeys),
    /// The key received, or failed: no payload is expected.
    Ended,
}

impl DesktopAppPairing {
    /// Starts the pairing of `support_key` on `nameplate`, from the user of
    /// `user_name` and `user_photo`, which the key's box carries.
    pub fn new(
        nameplate: Nameplate,
        support_key: SupportKey,
        user_name: UserName,
        user_photo: Option<UserPhoto>,
    ) -> Self {
        let pairing_code = PairingCode::draw(nameplate);
        let session_id = random_bytes();
        let scalar = cpace::sample_scalar();
        let generator = cpace::calculate_generator(pairing_code.password(), CHANNEL_IDENTIFIER, &session_id);
        let (decapsulation_key, encapsulation_key) =
            portable::generate_key_pair(random_bytes::<KEY_GENERATION_SEED_SIZE>()).into_parts();
        Self {
            pairing_code,
            session_id,
            share: cpace::scalar_mult(&scalar, &generator),
            scalar,
            encapsulation_key: encapsulation_key.into(),
            support_key,
            user_name,
            user_photo,
            state: State::AwaitingShare(Box::new(decapsulation_key)),
        }
    }

    /// The code to show the user, who tells the helper.
    pub fn pairing_code(&self) -> PairingCode {
        self.pairing_code
    }

    /// The first payload, to send once the nameplate is open.
    pub fn start_payload(&self) -> String {
        PairingPayload::Start {
            session_id: self.session_id,
            share: self.share,
            encapsulation_key: self.encapsulation_key,
        }
        .to_json()
    }

    /// Takes the support app's next payload. Any error ends the pairing.
    pub fn receive(&mut self, payload: &str) -> Result<DesktopAppPairingStep, PairingError> {
        let state = std::mem::replace(&mut self.state, State::Ended);
        let (next_state, step) = self.advance(state, PairingPayload::from_json(payload)?)?;
        self.state = next_state;
        Ok(step)
    }

    fn advance(&self, state: State, payload: PairingPayload) -> Result<(State, DesktopAppPairingStep), PairingError> {
        match (state, payload) {
            (
                State::AwaitingShare(decapsulation_key),
                PairingPayload::Share { share: support_app_share, ciphertext },
            ) => {
                // ML-KEM rejects implicitly: a changed ciphertext gives
                // another shared key, so keys that the support app lacks.
                let ml_kem_shared_key = portable::decapsulate(&decapsulation_key, &ciphertext.into());
                let pairing_transcript = PairingTranscript {
                    session_id: &self.session_id,
                    desktop_app_share: &self.share,
                    support_app_share: &support_app_share,
                    encapsulation_key: &self.encapsulation_key,
                    ciphertext: &ciphertext,
                };
                let pairing_keys =
                    PairingKeys::derive(&self.scalar, &support_app_share, &pairing_transcript, &ml_kem_shared_key)
                        .ok_or(PairingError::WrongPairingCode)?;
                let key_box =
                    pairing_keys.seal_support_key(&self.support_key, &self.user_name, self.user_photo.as_ref());
                let payload = PairingPayload::Key { sealed_box: key_box }.to_json();
                Ok((State::AwaitingReceived(pairing_keys), DesktopAppPairingStep::Send(payload)))
            }
            (State::AwaitingReceived(pairing_keys), PairingPayload::Received { sealed_box }) => {
                pairing_keys.open_received(&sealed_box)?;
                Ok((State::Ended, DesktopAppPairingStep::KeyReceived))
            }
            (
                State::AwaitingShare(_) | State::AwaitingReceived(_) | State::Ended,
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
    use crate::{ClientMessage, PairingCode, RequestId, SupportAppPairing, SupportAppPairingStep};

    fn sent_payload(step: SupportAppPairingStep) -> String {
        match step {
            SupportAppPairingStep::Send(payload) => payload,
            SupportAppPairingStep::KeyReceived { .. } => {
                panic!("the support app received a key before sending its share")
            }
        }
    }

    fn received_payload(step: SupportAppPairingStep) -> String {
        match step {
            SupportAppPairingStep::KeyReceived { received_payload, .. } => received_payload,
            SupportAppPairingStep::Send(_) => panic!("the support app sent a payload instead of receiving the key"),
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

    #[test]
    fn the_desktop_app_sends_the_key_box_after_the_support_apps_share() {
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
        let step = desktop_app_pairing.receive(&share_payload).unwrap();

        // Verify
        assert!(
            matches!(step, DesktopAppPairingStep::Send(payload) if payload.starts_with(r#"{"step":"key","box":""#))
        );
    }

    #[test]
    fn the_desktop_app_learns_that_the_support_app_received_the_key() {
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
        let received_payload = received_payload(support_app_pairing.receive(&key_payload).unwrap());

        // Exercise
        let step = desktop_app_pairing.receive(&received_payload).unwrap();

        // Verify
        assert_eq!(step, DesktopAppPairingStep::KeyReceived);
    }

    #[test]
    fn the_key_box_of_the_longest_name_and_the_largest_photo_fits_the_relay_servers_limits() {
        // Setup SUT
        // A control character, which JSON escapes in 6 bytes, is the longest
        // character of a name.
        let user_name = UserName::parse(&"\u{1}".repeat(UserName::MAXIMUM_CHARACTERS)).unwrap();
        let user_photo = UserPhoto::parse(vec![0xFF; UserPhoto::MAXIMUM_LENGTH]).unwrap();
        let mut desktop_app_pairing =
            DesktopAppPairing::new(Nameplate::new(12).unwrap(), SupportKey::generate(), user_name, Some(user_photo));
        let mut support_app_pairing = SupportAppPairing::new(desktop_app_pairing.pairing_code());
        let share_payload = sent_payload(support_app_pairing.receive(&desktop_app_pairing.start_payload()).unwrap());

        // Exercise
        let key_payload = key_payload(desktop_app_pairing.receive(&share_payload).unwrap());
        let send_nameplate = ClientMessage::SendNameplate {
            request_id: RequestId(u64::MAX),
            nameplate: Nameplate::new(12).unwrap(),
            payload: key_payload.clone(),
        };
        let frame = serde_json::to_string(&send_nameplate).unwrap();

        // Verify
        assert!(
            key_payload.len() <= ClientMessage::MAXIMUM_PAYLOAD_LENGTH
                && frame.len() <= ClientMessage::MAXIMUM_FRAME_LENGTH,
            "a payload of {} bytes in a frame of {} bytes",
            key_payload.len(),
            frame.len()
        );
    }

    #[test]
    fn a_received_box_of_another_pairing_is_refused_as_a_wrong_code() {
        // Setup SUT
        let mut desktop_app_pairing = DesktopAppPairing::new(
            Nameplate::new(12).unwrap(),
            SupportKey::generate(),
            UserName::parse("Goda").unwrap(),
            None,
        );
        let mut support_app_pairing = SupportAppPairing::new(desktop_app_pairing.pairing_code());
        let share_payload = sent_payload(support_app_pairing.receive(&desktop_app_pairing.start_payload()).unwrap());
        desktop_app_pairing.receive(&share_payload).unwrap();
        let mut other_desktop_app_pairing = DesktopAppPairing::new(
            Nameplate::new(34).unwrap(),
            SupportKey::generate(),
            UserName::parse("Goda").unwrap(),
            None,
        );
        let mut other_support_app_pairing = SupportAppPairing::new(other_desktop_app_pairing.pairing_code());
        let other_share_payload =
            sent_payload(other_support_app_pairing.receive(&other_desktop_app_pairing.start_payload()).unwrap());
        let other_key_payload = key_payload(other_desktop_app_pairing.receive(&other_share_payload).unwrap());
        let other_received_payload = received_payload(other_support_app_pairing.receive(&other_key_payload).unwrap());

        // Exercise
        let result = desktop_app_pairing.receive(&other_received_payload);

        // Verify
        assert_eq!(result, Err(PairingError::WrongPairingCode));
    }

    #[test]
    fn a_second_share_is_refused_so_that_a_pairing_code_allows_one_guess() {
        // Setup SUT
        let mut desktop_app_pairing = DesktopAppPairing::new(
            Nameplate::new(12).unwrap(),
            SupportKey::generate(),
            UserName::parse("Goda").unwrap(),
            None,
        );
        let mut guessing_support_app_pairing = SupportAppPairing::new(PairingCode::parse("012000000").unwrap());
        let guessed_share_payload =
            sent_payload(guessing_support_app_pairing.receive(&desktop_app_pairing.start_payload()).unwrap());
        desktop_app_pairing.receive(&guessed_share_payload).unwrap();
        let mut support_app_pairing = SupportAppPairing::new(desktop_app_pairing.pairing_code());
        let share_payload = sent_payload(support_app_pairing.receive(&desktop_app_pairing.start_payload()).unwrap());

        // Exercise
        let result = desktop_app_pairing.receive(&share_payload);

        // Verify
        assert_eq!(result, Err(PairingError::UnexpectedStep));
    }

    #[test]
    fn a_share_that_gives_the_identity_fails_as_a_wrong_code() {
        // Setup SUT
        let mut desktop_app_pairing = DesktopAppPairing::new(
            Nameplate::new(12).unwrap(),
            SupportKey::generate(),
            UserName::parse("Goda").unwrap(),
            None,
        );

        // Exercise
        let result = desktop_app_pairing.receive(&format!(
            r#"{{"step":"share","share":"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA","ciphertext":"{}"}}"#,
            crate::base64url::encode(&[0; 1088])
        ));

        // Verify
        assert_eq!(result, Err(PairingError::WrongPairingCode));
    }

    #[test]
    fn a_received_box_before_the_share_ends_the_pairing() {
        // Setup SUT
        let mut desktop_app_pairing = DesktopAppPairing::new(
            Nameplate::new(12).unwrap(),
            SupportKey::generate(),
            UserName::parse("Goda").unwrap(),
            None,
        );

        // Exercise
        let result = desktop_app_pairing.receive(r#"{"step":"received","box":"AQ"}"#);

        // Verify
        assert_eq!(result, Err(PairingError::UnexpectedStep));
    }

    #[test]
    fn a_payload_that_is_not_json_is_invalid() {
        // Setup SUT
        let mut desktop_app_pairing = DesktopAppPairing::new(
            Nameplate::new(12).unwrap(),
            SupportKey::generate(),
            UserName::parse("Goda").unwrap(),
            None,
        );

        // Exercise
        let result = desktop_app_pairing.receive("share");

        // Verify
        assert!(matches!(result, Err(PairingError::InvalidPayload(_))));
    }
}
