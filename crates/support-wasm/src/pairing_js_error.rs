use cyrano_support_protocol::PairingError;
use wasm_bindgen::JsError;

use crate::js_error::js_error;

/// The error that a pairing's `receive` throws: `wrongPairingCode`,
/// `unexpectedStep` or `invalidPayload`.
pub(crate) fn pairing_js_error(pairing_error: &PairingError) -> JsError {
    match pairing_error {
        PairingError::WrongPairingCode => js_error("wrongPairingCode", pairing_error),
        PairingError::UnexpectedStep => js_error("unexpectedStep", pairing_error),
        PairingError::InvalidPayload(_) => js_error("invalidPayload", pairing_error),
    }
}
