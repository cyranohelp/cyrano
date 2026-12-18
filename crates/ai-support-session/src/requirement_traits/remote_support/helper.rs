use std::fmt;
use std::sync::Arc;

/// A helper who has their support key, who may call the user, as the
/// desktop app keeps them.
#[derive(Clone, PartialEq, Eq)]
pub struct Helper {
    /// What identifies them.
    pub id: String,
    pub name: String,
    /// A JPEG, when the user has set a photo of the helper.
    pub photo: Option<Arc<[u8]>>,
}

impl fmt::Debug for Helper {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Helper")
            .field("id", &self.id)
            .field("name", &self.name)
            .field("has_photo", &self.photo.is_some())
            .finish()
    }
}
