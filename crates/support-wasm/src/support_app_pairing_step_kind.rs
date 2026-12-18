use wasm_bindgen::prelude::wasm_bindgen;

/// What a `SupportAppPairingStep` asks of the support app: in TypeScript,
/// `"send" | "keyReceived"`.
#[wasm_bindgen]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SupportAppPairingStepKind {
    /// Send `payload` to the nameplate.
    Send = "send",
    /// The support key arrived: send `payload`, close the nameplate, and ask
    /// the helper to save `supportKeyText`.
    KeyReceived = "keyReceived",
}
