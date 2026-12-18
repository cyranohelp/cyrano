use std::fmt;
use std::time::SystemTime;

use crate::{HelperId, ShownName};

/// A helper whom the user has added, as the desktop app keeps
/// them. Their support key is in the keychain: see
/// [`crate::StoredSupportKey`]. Loading checks every field, so code past it
/// trusts them.
#[derive(Clone, PartialEq, Eq)]
pub struct HelperRecord {
    pub id: HelperId,
    pub name: ShownName,
    /// A JPEG of at most `HelpersFile::MAXIMUM_PHOTO_LENGTH` bytes, when the
    /// user has set a photo.
    pub photo: Option<Vec<u8>>,
    /// When the helper received their support key: until then, they
    /// cannot call the user.
    pub key_received_at: Option<SystemTime>,
}

impl fmt::Debug for HelperRecord {
    /// Leaves out the photo's bytes.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("HelperRecord")
            .field("id", &self.id)
            .field("name", &self.name)
            .field("has_photo", &self.photo.is_some())
            .field("key_received_at", &self.key_received_at)
            .finish()
    }
}
