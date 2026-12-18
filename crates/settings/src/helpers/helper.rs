use std::sync::Arc;
use std::time::SystemTime;

use cyrano_configuration::{HelperId, ShownName};

/// A helper as the helpers page lists them: added by the
/// user, with or without their support key yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Helper {
    /// What identifies them, which the other methods of
    /// [`crate::HelperList`] take.
    pub id: HelperId,
    pub name: ShownName,
    /// A JPEG of at most `HelpersFile::MAXIMUM_PHOTO_LENGTH` bytes.
    pub photo: Option<Arc<[u8]>>,
    /// When they received their support key; `None` while pending.
    pub key_received_at: Option<SystemTime>,
}
