use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::base64url;

/// The photo that the user chose of themself in the desktop app, which their
/// helpers see: what pairing gives the support app beside the user's name, and
/// what each `open` shows. A JPEG of at most [`UserPhoto::MAXIMUM_LENGTH`]
/// bytes, in base64url as it travels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserPhoto(Vec<u8>);

impl UserPhoto {
    /// So that an `open`, or the pairing's key box, in base64url and sealed,
    /// stays well within the 16 KiB of a room message or a payload.
    pub const MAXIMUM_LENGTH: usize = 8 * 1024;

    /// `jpeg`: an error, which says why, when it is longer than
    /// [`UserPhoto::MAXIMUM_LENGTH`].
    pub fn parse(jpeg: Vec<u8>) -> Result<UserPhoto, String> {
        if jpeg.len() > UserPhoto::MAXIMUM_LENGTH {
            return Err(format!("a user's photo has at most {} bytes", UserPhoto::MAXIMUM_LENGTH));
        }
        Ok(UserPhoto(jpeg))
    }

    /// The photo of `text`, its base64url without padding.
    pub fn from_text(text: &str) -> Result<UserPhoto, String> {
        UserPhoto::parse(base64url::decode(text).ok_or("a user's photo is not base64url without padding")?)
    }

    /// The photo's base64url without padding, as it travels.
    pub fn to_text(&self) -> String {
        base64url::encode(&self.0)
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

impl Serialize for UserPhoto {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_text())
    }
}

impl<'de> Deserialize<'de> for UserPhoto {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        UserPhoto::from_text(&text).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_photo_of_the_largest_length_is_accepted() {
        // Exercise and verify
        assert!(UserPhoto::parse(vec![0x5A; UserPhoto::MAXIMUM_LENGTH]).is_ok());
    }

    #[test]
    fn a_photo_over_its_limit_is_refused() {
        // Exercise and verify
        assert!(UserPhoto::parse(vec![0x5A; UserPhoto::MAXIMUM_LENGTH + 1]).is_err());
    }

    #[test]
    fn a_photo_reads_back_from_its_text() {
        // Setup SUT
        let user_photo = UserPhoto::parse(vec![0xFF, 0xD8, 0xFF, 0xE0]).unwrap();

        // Exercise
        let read_user_photo = UserPhoto::from_text(&user_photo.to_text());

        // Verify
        assert_eq!(read_user_photo, Ok(user_photo));
    }

    #[test]
    fn a_text_that_is_not_base64url_is_refused() {
        // Exercise and verify
        assert!(UserPhoto::from_text("_9j_4A==").is_err());
    }
}
