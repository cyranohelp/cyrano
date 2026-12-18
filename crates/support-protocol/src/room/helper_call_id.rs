use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::base64url;
use crate::random_bytes::random_bytes;

/// The identifier of one helper call, which the support app that calls
/// draws: 16 random bytes, in base64url as it travels.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct HelperCallId([u8; 16]);

impl HelperCallId {
    pub fn generate() -> Self {
        Self(random_bytes())
    }
}

impl fmt::Display for HelperCallId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&base64url::encode(&self.0))
    }
}

impl fmt::Debug for HelperCallId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "HelperCallId({self})")
    }
}

impl Serialize for HelperCallId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for HelperCallId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        base64url::deserialize_array(deserializer).map(Self)
    }
}
