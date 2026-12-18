use wasm_bindgen::prelude::wasm_bindgen;

/// What a `DesktopAppPairingStep` asks of the desktop app: in TypeScript,
/// `"send" | "keyReceived"`.
#[wasm_bindgen]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DesktopAppPairingStepKind {
    /// Send `payload` to the nameplate.
    Send = "send",
    /// The support app has the support key: close the nameplate.
    KeyReceived = "keyReceived",
}
