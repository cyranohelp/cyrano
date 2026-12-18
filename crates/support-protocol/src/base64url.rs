//! Byte strings as they travel: base64url without padding. Decoding rejects
//! padding and non-canonical trailing bits, so that each byte string has one
//! text form.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::de::Error;
use serde::{Deserialize, Deserializer, Serializer};

pub(crate) fn encode(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

pub(crate) fn decode(text: &str) -> Option<Vec<u8>> {
    URL_SAFE_NO_PAD.decode(text).ok()
}

/// Decodes exactly `N` bytes.
pub(crate) fn decode_array<const N: usize>(text: &str) -> Option<[u8; N]> {
    decode(text)?.try_into().ok()
}

/// `#[serde(with = "crate::base64url")]` for a `Vec<u8>` field.
pub(crate) fn serialize<S: Serializer>(bytes: &[u8], serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&encode(bytes))
}

/// `#[serde(with = "crate::base64url")]` for a `Vec<u8>` field.
pub(crate) fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<u8>, D::Error> {
    let text = String::deserialize(deserializer)?;
    decode(&text).ok_or_else(|| D::Error::custom("not base64url without padding"))
}

/// Deserializes the base64url text of exactly `N` bytes.
pub(crate) fn deserialize_array<'de, D: Deserializer<'de>, const N: usize>(
    deserializer: D,
) -> Result<[u8; N], D::Error> {
    let text = String::deserialize(deserializer)?;
    decode_array(&text).ok_or_else(|| D::Error::custom(format!("not {N} bytes in base64url without padding")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decoding_rejects_padding() {
        // Exercise and verify
        assert_eq!(decode("AQ=="), None);
    }

    #[test]
    fn decoding_rejects_non_canonical_trailing_bits() {
        // Exercise and verify
        assert_eq!(decode("AR"), None);
    }

    #[test]
    fn decoding_reverses_encoding() {
        // Exercise
        let bytes = vec![0xfb, 0xff, 0x01];
        let decoded = decode(&encode(&bytes));

        // Verify
        assert_eq!(decoded, Some(bytes));
    }
}
