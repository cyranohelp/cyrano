use std::fmt;

use crate::InvalidSupportKeyText;
use crate::keys::crockford_base32;
use crate::random_bytes::random_bytes;

const TEXT_PREFIX: &str = "CyranoKey_";

/// The 32 random bytes that the desktop app draws for one helper, from which
/// the keys of their room derive: see [`crate::RoomKeys`]. Its text form,
/// which the helper keeps in a password manager, is `CyranoKey_`
/// followed by the key in Crockford's base32.
#[derive(Clone, PartialEq, Eq)]
pub struct SupportKey([u8; 32]);

impl SupportKey {
    /// Draws a new support key.
    pub fn generate() -> Self {
        Self(random_bytes())
    }

    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// The text form: `CyranoKey_` and 52 symbols of Crockford's base32.
    pub fn to_text(&self) -> String {
        format!("{TEXT_PREFIX}{}", crockford_base32::encode(&self.0))
    }

    /// Parses the text form, as a person pastes it: surrounding whitespace is
    /// ignored, and the symbols are read as Crockford's decoding reads them.
    pub fn from_text(text: &str) -> Result<Self, InvalidSupportKeyText> {
        let symbols = text.trim().strip_prefix(TEXT_PREFIX).ok_or(InvalidSupportKeyText)?;
        let bytes = crockford_base32::decode(symbols).ok_or(InvalidSupportKeyText)?;
        bytes.try_into().map(Self).map_err(|_| InvalidSupportKeyText)
    }
}

/// Never prints the key, which would end up in logs.
impl fmt::Debug for SupportKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SupportKey(..)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_text_form_is_the_prefix_and_52_symbols() {
        // Setup SUT
        let support_key = SupportKey::from_bytes([0; 32]);

        // Exercise
        let text = support_key.to_text();

        // Verify
        assert_eq!(text, format!("CyranoKey_{}", "0".repeat(52)));
    }

    #[test]
    fn parsing_the_text_form_gives_back_the_key() {
        // Setup SUT
        let support_key = SupportKey::generate();

        // Exercise
        let parsed = SupportKey::from_text(&format!("  {}\n", support_key.to_text()));

        // Verify
        assert_eq!(parsed, Ok(support_key));
    }

    #[test]
    fn parsing_reads_lowercase_and_ambiguous_letters_as_crockford_does() {
        // Exercise
        let parsed = SupportKey::from_text(&format!("CyranoKey_{}", "iLoO".repeat(13)));

        // Verify
        assert_eq!(parsed.map(|support_key| support_key.to_text()), Ok(format!("CyranoKey_{}", "1100".repeat(13))));
    }

    #[test]
    fn parsing_rejects_a_text_without_the_prefix() {
        // Exercise and verify
        assert_eq!(SupportKey::from_text(&"0".repeat(52)), Err(InvalidSupportKeyText));
    }

    #[test]
    fn parsing_rejects_a_key_of_the_wrong_length() {
        // Exercise and verify
        assert_eq!(SupportKey::from_text(&format!("CyranoKey_{}", "0".repeat(48))), Err(InvalidSupportKeyText));
    }

    #[test]
    fn two_generated_keys_differ() {
        // Exercise and verify
        assert_ne!(SupportKey::generate(), SupportKey::generate());
    }
}
