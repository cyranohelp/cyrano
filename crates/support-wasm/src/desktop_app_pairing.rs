use cyrano_support_protocol::{Nameplate, UserName, UserPhoto};
use wasm_bindgen::JsError;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::js_error::js_error;
use crate::pairing_js_error::pairing_js_error;
use crate::{DesktopAppPairingStep, SupportKey};

/// The desktop app's side of the pairing, which the support app
/// never runs: its tests play the desktop app with it. Create it on the
/// nameplate that `openNameplate` gave, send `startPayload()`, then pass each
/// payload of the support app to `receive()`.
#[wasm_bindgen]
pub struct DesktopAppPairing {
    desktop_app_pairing: cyrano_support_protocol::DesktopAppPairing,
}

#[wasm_bindgen]
impl DesktopAppPairing {
    /// `new DesktopAppPairing(nameplate: string, supportKey: SupportKey,
    /// userName: string, userPhoto?: string)`: draws the pairing code on
    /// `nameplate`, three digits, for the user of `userName` and of `userPhoto`,
    /// in base64url without padding, if they have one. Throws
    /// `invalidNameplate`, `invalidUserName` or `invalidUserPhoto`.
    #[wasm_bindgen(constructor)]
    pub fn new(
        nameplate: &str,
        #[wasm_bindgen(js_name = supportKey)] support_key: &SupportKey,
        #[wasm_bindgen(js_name = userName)] user_name: &str,
        #[wasm_bindgen(js_name = userPhoto)] user_photo: Option<String>,
    ) -> Result<DesktopAppPairing, JsError> {
        let nameplate =
            Nameplate::from_text(nameplate).ok_or_else(|| js_error("invalidNameplate", "not three digits"))?;
        let user_name = UserName::parse(user_name).map_err(|error| js_error("invalidUserName", error))?;
        let user_photo = user_photo
            .map(|user_photo| UserPhoto::from_text(&user_photo))
            .transpose()
            .map_err(|error| js_error("invalidUserPhoto", error))?;
        Ok(DesktopAppPairing {
            desktop_app_pairing: cyrano_support_protocol::DesktopAppPairing::new(
                nameplate,
                support_key.support_key.clone(),
                user_name,
                user_photo,
            ),
        })
    }

    /// `pairingCode(): string`: the code to show, such as `"123 456 789"`.
    #[wasm_bindgen(js_name = pairingCode)]
    pub fn pairing_code(&self) -> String {
        self.desktop_app_pairing.pairing_code().to_string()
    }

    /// `startPayload(): string`: the first payload to send.
    #[wasm_bindgen(js_name = startPayload)]
    pub fn start_payload(&self) -> String {
        self.desktop_app_pairing.start_payload()
    }

    /// `receive(payload: string): DesktopAppPairingStep`: takes the support
    /// app's next payload. Throws `wrongPairingCode`, `unexpectedStep` or
    /// `invalidPayload`.
    pub fn receive(&mut self, payload: &str) -> Result<DesktopAppPairingStep, JsError> {
        let step = self.desktop_app_pairing.receive(payload).map_err(|error| pairing_js_error(&error))?;
        Ok(DesktopAppPairingStep::from(step))
    }
}
