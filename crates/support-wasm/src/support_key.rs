use wasm_bindgen::JsError;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::js_error::js_error;

/// A support key, which the support app holds in memory only: from the
/// pairing, or from the password manager when the helper unlocks.
/// Free it with `free()` once the support app locks.
#[wasm_bindgen]
pub struct SupportKey {
    pub(crate) support_key: cyrano_support_protocol::SupportKey,
}

#[wasm_bindgen]
impl SupportKey {
    /// `SupportKey.generate(): SupportKey`: draws a new support key, as the
    /// desktop app does; the support app's tests play the desktop app with it.
    pub fn generate() -> SupportKey {
        SupportKey { support_key: cyrano_support_protocol::SupportKey::generate() }
    }

    /// `SupportKey.fromText(text: string): SupportKey`: the support key of its
    /// text form, `CyranoKey_…`, as the password manager fills it in. Throws
    /// `invalidSupportKeyText`.
    #[wasm_bindgen(js_name = fromText)]
    pub fn from_text(text: &str) -> Result<SupportKey, JsError> {
        let support_key = cyrano_support_protocol::SupportKey::from_text(text)
            .map_err(|error| js_error("invalidSupportKeyText", error))?;
        Ok(SupportKey { support_key })
    }

    /// `toText(): string`: the text form, `CyranoKey_` and 52 letters and
    /// digits, for the helper's password manager.
    #[wasm_bindgen(js_name = toText)]
    pub fn to_text(&self) -> String {
        self.support_key.to_text()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_support_key_read_from_its_text_has_the_same_text() {
        // Setup SUT
        let support_key = SupportKey::generate();

        // Exercise
        let read_support_key = SupportKey::from_text(&support_key.to_text()).unwrap();

        // Verify
        assert_eq!(read_support_key.to_text(), support_key.to_text());
    }
}
