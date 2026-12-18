use wasm_bindgen::prelude::wasm_bindgen;

use crate::DesktopAppPairingStepKind;

/// What the desktop app does after a payload of the support app.
#[wasm_bindgen(getter_with_clone)]
pub struct DesktopAppPairingStep {
    /// `kind: DesktopAppPairingStepKind`.
    #[wasm_bindgen(readonly)]
    pub kind: DesktopAppPairingStepKind,
    /// `payload: string | undefined`: for `send`, the box of the support key.
    #[wasm_bindgen(readonly)]
    pub payload: Option<String>,
}

impl From<cyrano_support_protocol::DesktopAppPairingStep> for DesktopAppPairingStep {
    fn from(step: cyrano_support_protocol::DesktopAppPairingStep) -> Self {
        match step {
            cyrano_support_protocol::DesktopAppPairingStep::Send(payload) => {
                DesktopAppPairingStep { kind: DesktopAppPairingStepKind::Send, payload: Some(payload) }
            }
            cyrano_support_protocol::DesktopAppPairingStep::KeyReceived => {
                DesktopAppPairingStep { kind: DesktopAppPairingStepKind::KeyReceived, payload: None }
            }
        }
    }
}
