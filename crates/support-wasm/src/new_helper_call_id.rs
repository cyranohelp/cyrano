use cyrano_support_protocol::HelperCallId;
use wasm_bindgen::prelude::wasm_bindgen;

/// `newHelperCallId(): string`: a new helper call's ID, in base64url,
/// which the support app draws for each helper call.
#[wasm_bindgen(js_name = newHelperCallId)]
pub fn new_helper_call_id() -> String {
    HelperCallId::generate().to_string()
}
