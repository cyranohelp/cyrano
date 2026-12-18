use std::collections::HashSet;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::{Deserialize, Serialize};

use crate::{HelperId, HelperRecord, HelpersFile, ShownName, UserProfile};

/// The version of the file's format.
const FORMAT_VERSION: u32 = 2;
/// Every JPEG starts with its start-of-image marker.
const JPEG_START: [u8; 2] = [0xFF, 0xD8];

/// `helpers.json` as written: byte strings in base64url without
/// padding, as the support protocol writes them, and times in seconds since
/// the Unix epoch.
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct StoredHelpers {
    version: u32,
    /// The user's own name and photo, which the helpers see, once set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    user: Option<StoredUserProfile>,
    helpers: Vec<StoredHelper>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct StoredUserProfile {
    name: String,
    photo: Option<String>,
}

/// What the file holds, checked.
pub(crate) struct HelpersFileContents {
    pub(crate) user_profile: Option<UserProfile>,
    pub(crate) helper_records: Vec<HelperRecord>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct StoredHelper {
    id: String,
    name: String,
    photo: Option<String>,
    key_received_at: Option<u64>,
}

impl StoredHelpers {
    /// The file's form of `helper_records`, once their photos are checked as
    /// loading checks them, so that the file never holds what it would
    /// refuse. Their names are shown names already.
    pub(crate) fn of(helpers_file_contents: &HelpersFileContents) -> Result<StoredHelpers, String> {
        let user = helpers_file_contents.user_profile.as_ref().map(StoredUserProfile::of).transpose()?;
        let helpers = helpers_file_contents.helper_records.iter().map(StoredHelper::of).collect::<Result<_, _>>()?;
        Ok(StoredHelpers { version: FORMAT_VERSION, user, helpers })
    }

    /// The contents, once every field is checked. The file is an untrusted
    /// boundary: anyone may have edited it.
    pub(crate) fn into_contents(self) -> Result<HelpersFileContents, String> {
        if self.version != FORMAT_VERSION {
            return Err(format!("its version is {}, not {FORMAT_VERSION}", self.version));
        }
        let user_profile = self.user.map(StoredUserProfile::into_user_profile).transpose()?;
        let mut helper_ids = HashSet::new();
        let helper_records = self
            .helpers
            .into_iter()
            .map(|stored_helper| {
                let helper_record = stored_helper.into_record()?;
                if !helper_ids.insert(helper_record.id) {
                    return Err(format!("{} is there twice", helper_record.id));
                }
                Ok(helper_record)
            })
            .collect::<Result<_, _>>()?;
        Ok(HelpersFileContents { user_profile, helper_records })
    }
}

impl StoredUserProfile {
    fn of(user_profile: &UserProfile) -> Result<StoredUserProfile, String> {
        check_photo(user_profile.photo.as_deref(), HelpersFile::MAXIMUM_USER_PHOTO_LENGTH)
            .map_err(|problem| format!("the user: {problem}"))?;
        Ok(StoredUserProfile {
            name: user_profile.name.to_string(),
            photo: user_profile.photo.as_ref().map(|photo| URL_SAFE_NO_PAD.encode(photo)),
        })
    }

    fn into_user_profile(self) -> Result<UserProfile, String> {
        let describe = |problem: String| format!("the user: {problem}");
        let name = ShownName::try_from(self.name).map_err(describe)?;
        let photo = decode_photo(self.photo).map_err(describe)?;
        check_photo(photo.as_deref(), HelpersFile::MAXIMUM_USER_PHOTO_LENGTH).map_err(describe)?;
        Ok(UserProfile { name, photo })
    }
}

impl StoredHelper {
    fn of(helper_record: &HelperRecord) -> Result<StoredHelper, String> {
        check_photo(helper_record.photo.as_deref(), HelpersFile::MAXIMUM_PHOTO_LENGTH)
            .map_err(|problem| format!("the helper {}: {problem}", helper_record.id))?;
        Ok(StoredHelper {
            id: helper_record.id.to_string(),
            name: helper_record.name.to_string(),
            photo: helper_record.photo.as_ref().map(|photo| URL_SAFE_NO_PAD.encode(photo)),
            key_received_at: helper_record.key_received_at.map(seconds_since_epoch),
        })
    }

    fn into_record(self) -> Result<HelperRecord, String> {
        let id_text = self.id;
        let describe = |problem: String| format!("the helper {id_text}: {problem}");
        let id = HelperId::from_text(&id_text).ok_or_else(|| describe("the ID is not 16 bytes".to_string()))?;
        let name = ShownName::try_from(self.name).map_err(describe)?;
        let photo = decode_photo(self.photo).map_err(describe)?;
        check_photo(photo.as_deref(), HelpersFile::MAXIMUM_PHOTO_LENGTH).map_err(describe)?;
        Ok(HelperRecord {
            id,
            name,
            photo,
            key_received_at: self.key_received_at.map(time_of).transpose().map_err(describe)?,
        })
    }
}

fn decode_photo(photo: Option<String>) -> Result<Option<Vec<u8>>, String> {
    photo
        .map(|photo| URL_SAFE_NO_PAD.decode(photo).map_err(|error| format!("the photo is not base64url: {error}")))
        .transpose()
}

/// Whether `photo` is a JPEG of at most `maximum_photo_length` bytes.
fn check_photo(photo: Option<&[u8]>, maximum_photo_length: usize) -> Result<(), String> {
    if photo.is_some_and(|photo| photo.len() > maximum_photo_length || !photo.starts_with(&JPEG_START)) {
        return Err(format!("the photo is not a JPEG of at most {maximum_photo_length} bytes"));
    }
    Ok(())
}

fn seconds_since_epoch(time: SystemTime) -> u64 {
    // A time before 1970 cannot come from the clock.
    time.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}

/// The time `seconds_since_epoch` after the epoch, unless the system cannot
/// hold it, as a hand-edited file may ask.
fn time_of(seconds_since_epoch: u64) -> Result<SystemTime, String> {
    UNIX_EPOCH
        .checked_add(Duration::from_secs(seconds_since_epoch))
        .ok_or_else(|| format!("{seconds_since_epoch} seconds since 1970 is not a time"))
}
