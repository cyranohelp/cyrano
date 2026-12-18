use std::fmt;

use crate::ShownName;

/// The user's own name and photo, which the helpers see: the support app
/// saves the support key under the name, and shows both while the user waits
/// in a remote support session. Loading checks them, so code past it trusts
/// them.
#[derive(Clone, PartialEq, Eq)]
pub struct UserProfile {
    pub name: ShownName,
    /// A JPEG of at most `HelpersFile::MAXIMUM_USER_PHOTO_LENGTH` bytes, when
    /// the user has set a photo.
    pub photo: Option<Vec<u8>>,
}

impl fmt::Debug for UserProfile {
    /// Leaves out the photo's bytes.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("UserProfile")
            .field("name", &self.name)
            .field("has_photo", &self.photo.is_some())
            .finish()
    }
}
