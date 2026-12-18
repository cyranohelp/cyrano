use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::base64url;
use crate::random_bytes::random_bytes;

/// The identifier of one remote support session, which the user's desktop app
/// draws: 16 random bytes, in base64url as it travels.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct RemoteSupportSessionId([u8; 16]);

impl RemoteSupportSessionId {
    pub fn generate() -> Self {
        Self(random_bytes())
    }
}

impl fmt::Display for RemoteSupportSessionId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&base64url::encode(&self.0))
    }
}

impl fmt::Debug for RemoteSupportSessionId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "RemoteSupportSessionId({self})")
    }
}

impl Serialize for RemoteSupportSessionId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for RemoteSupportSessionId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        base64url::deserialize_array(deserializer).map(Self)
    }
}
