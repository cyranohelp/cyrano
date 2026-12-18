use wasm_bindgen::prelude::wasm_bindgen;

use crate::SupportAppPairingStepKind;

/// What the support app does after a payload of the desktop app.
#[wasm_bindgen(getter_with_clone)]
pub struct SupportAppPairingStep {
    /// `kind: SupportAppPairingStepKind`.
    #[wasm_bindgen(readonly)]
    pub kind: SupportAppPairingStepKind,
    /// `payload: string`: the payload to send to the nameplate: for `send`,
    /// the support app's share and ciphertext; for `keyReceived`, the box
    /// that tells the desktop app.
    #[wasm_bindgen(readonly)]
    pub payload: String,
    /// `supportKeyText: string | undefined`: for `keyReceived`, the support
    /// key's text form, for the password manager.
    #[wasm_bindgen(readonly, js_name = supportKeyText)]
    pub support_key_text: Option<String>,
    /// `userName: string | undefined`: for `keyReceived`, the name that the
    /// user gave themself, trimmed and at most 64 characters, under which
    /// the key is saved.
    #[wasm_bindgen(readonly, js_name = userName)]
    pub user_name: Option<String>,
    /// `userPhoto: string | undefined`: for `keyReceived`, the user's photo,
    /// a JPEG of at most 8 KiB in base64url without padding, or undefined
    /// when they have none.
    #[wasm_bindgen(readonly, js_name = userPhoto)]
    pub user_photo: Option<String>,
}

impl From<cyrano_support_protocol::SupportAppPairingStep> for SupportAppPairingStep {
    fn from(step: cyrano_support_protocol::SupportAppPairingStep) -> Self {
        match step {
            cyrano_support_protocol::SupportAppPairingStep::Send(payload) => SupportAppPairingStep {
                kind: SupportAppPairingStepKind::Send,
                payload,
                support_key_text: None,
                user_name: None,
                user_photo: None,
            },
            cyrano_support_protocol::SupportAppPairingStep::KeyReceived {
                support_key,
                user_name,
                user_photo,
                received_payload,
            } => SupportAppPairingStep {
                kind: SupportAppPairingStepKind::KeyReceived,
                payload: received_payload,
                support_key_text: Some(support_key.to_text()),
                user_name: Some(user_name.to_string()),
                user_photo: user_photo.map(|user_photo| user_photo.to_text()),
            },
        }
    }
}
