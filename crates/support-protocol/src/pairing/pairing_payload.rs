use serde::{Deserialize, Serialize};

use crate::PairingError;

/// The size of an ML-KEM-768 encapsulation key.
pub(crate) const ENCAPSULATION_KEY_SIZE: usize = 1184;
/// The size of an ML-KEM-768 ciphertext.
pub(crate) const CIPHERTEXT_SIZE: usize = 1088;

/// A payload of pairing, which the nameplate passes as JSON text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "step", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub(crate) enum PairingPayload {
    /// The desktop app's session identifier, CPace share and ML-KEM
    /// encapsulation key.
    Start {
        #[serde(
            serialize_with = "crate::base64url::serialize",
            deserialize_with = "crate::base64url::deserialize_array"
        )]
        session_id: [u8; 16],
        #[serde(
            serialize_with = "crate::base64url::serialize",
            deserialize_with = "crate::base64url::deserialize_array"
        )]
        share: [u8; 32],
        #[serde(
            serialize_with = "crate::base64url::serialize",
            deserialize_with = "crate::base64url::deserialize_array"
        )]
        encapsulation_key: [u8; ENCAPSULATION_KEY_SIZE],
    },
    /// The support app's CPace share, and its ML-KEM ciphertext to the
    /// desktop app's encapsulation key.
    Share {
        #[serde(
            serialize_with = "crate::base64url::serialize",
            deserialize_with = "crate::base64url::deserialize_array"
        )]
        share: [u8; 32],
        #[serde(
            serialize_with = "crate::base64url::serialize",
            deserialize_with = "crate::base64url::deserialize_array"
        )]
        ciphertext: [u8; CIPHERTEXT_SIZE],
    },
    /// The support key, in a box of the desktop app's key.
    Key {
        #[serde(rename = "box", with = "crate::base64url")]
        sealed_box: Vec<u8>,
    },
    /// The support app's receipt of the support key, in a box of the
    /// support app's key.
    Received {
        #[serde(rename = "box", with = "crate::base64url")]
        sealed_box: Vec<u8>,
    },
}

impl PairingPayload {
    pub(crate) fn from_json(json: &str) -> Result<Self, PairingError> {
        serde_json::from_str(json).map_err(|error| PairingError::InvalidPayload(error.to_string()))
    }

    pub(crate) fn to_json(&self) -> String {
        // Every field is a string.
        serde_json::to_string(self).expect("a pairing payload as JSON")
    }
}
