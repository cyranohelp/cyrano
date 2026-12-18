use cyrano_support_protocol::PairingCode;
use wasm_bindgen::JsError;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::SupportAppPairingStep;
use crate::js_error::js_error;
use crate::pairing_js_error::pairing_js_error;

/// The support app's side of the pairing: create it with
/// the pairing code that the helper typed, join `nameplate()` with
/// `joinNameplate`, then pass each `nameplatePayload`'s payload to
/// `receive()`. Any error ends the pairing: close the nameplate.
#[wasm_bindgen]
pub struct SupportAppPairing {
    support_app_pairing: cyrano_support_protocol::SupportAppPairing,
    nameplate: String,
}

#[wasm_bindgen]
impl SupportAppPairing {
    /// `new SupportAppPairing(pairingCode: string)`: the code's nine digits, with
    /// any whitespace among them. Throws `invalidPairingCode`.
    #[wasm_bindgen(constructor)]
    pub fn new(#[wasm_bindgen(js_name = pairingCode)] pairing_code: &str) -> Result<SupportAppPairing, JsError> {
        let pairing_code =
            PairingCode::parse(pairing_code).ok_or_else(|| js_error("invalidPairingCode", "not nine digits"))?;
        Ok(SupportAppPairing {
            support_app_pairing: cyrano_support_protocol::SupportAppPairing::new(pairing_code),
            nameplate: pairing_code.nameplate().to_string(),
        })
    }

    /// `nameplate(): string`: the nameplate to join, the code's first three
    /// digits.
    pub fn nameplate(&self) -> String {
        self.nameplate.clone()
    }

    /// `receive(payload: string): SupportAppPairingStep`: takes the desktop app's next
    /// payload. Throws `wrongPairingCode`, `unexpectedStep` or
    /// `invalidPayload`.
    pub fn receive(&mut self, payload: &str) -> Result<SupportAppPairingStep, JsError> {
        let step = self.support_app_pairing.receive(payload).map_err(|error| pairing_js_error(&error))?;
        Ok(SupportAppPairingStep::from(step))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DesktopAppPairing, SupportAppPairingStepKind, SupportKey};

    #[test]
    fn the_support_app_receives_the_desktop_apps_support_key() {
        // Setup SUT
        let support_key = SupportKey::generate();
        let mut desktop_app_pairing = DesktopAppPairing::new("007", &support_key, "Goda", None).unwrap();
        let mut support_app_pairing = SupportAppPairing::new(&desktop_app_pairing.pairing_code()).unwrap();
        let share_payload = support_app_pairing.receive(&desktop_app_pairing.start_payload()).unwrap().payload;
        let key_payload = desktop_app_pairing.receive(&share_payload).unwrap().payload.unwrap();

        // Exercise
        let step = support_app_pairing.receive(&key_payload).unwrap();

        // Verify
        assert_eq!(
            (step.kind, step.support_key_text),
            (SupportAppPairingStepKind::KeyReceived, Some(support_key.to_text()))
        );
    }

    #[test]
    fn the_support_app_receives_the_users_photo_in_base64url() {
        // Setup SUT
        let mut desktop_app_pairing =
            DesktopAppPairing::new("007", &SupportKey::generate(), "Goda", Some("_9j_4A".to_owned())).unwrap();
        let mut support_app_pairing = SupportAppPairing::new(&desktop_app_pairing.pairing_code()).unwrap();
        let share_payload = support_app_pairing.receive(&desktop_app_pairing.start_payload()).unwrap().payload;
        let key_payload = desktop_app_pairing.receive(&share_payload).unwrap().payload.unwrap();

        // Exercise
        let step = support_app_pairing.receive(&key_payload).unwrap();

        // Verify
        assert_eq!(step.user_photo, Some("_9j_4A".to_owned()));
    }

    #[test]
    fn the_nameplate_is_the_codes_first_three_digits() {
        // Exercise
        let support_app_pairing = SupportAppPairing::new("007 123 456").unwrap();

        // Verify
        assert_eq!(support_app_pairing.nameplate(), "007");
    }
}
