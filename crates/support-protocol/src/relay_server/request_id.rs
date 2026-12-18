use serde::{Deserialize, Serialize};

/// The number that a client gives a request, which its answer repeats.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RequestId(pub u64);
