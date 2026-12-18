use std::fmt::Display;

use wasm_bindgen::JsError;

/// The error that a binding throws: its message starts with a code, which
/// the support app can tell apart, then a colon and a description, such as
/// `wrongPairingCode: the pairing code is wrong`.
pub(crate) fn js_error(code: &str, description: impl Display) -> JsError {
    JsError::new(&format!("{code}: {description}"))
}
