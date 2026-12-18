use std::io::ErrorKind;
use std::path::Path;
use std::time::SystemTime;

use crate::helpers::stored_helpers::{HelpersFileContents, StoredHelpers};
use crate::{HelperId, HelperRecord, ShownName, UserProfile};

/// `helpers.json`, beside the configuration file: the helpers
/// whom the user has added, and the user's own name and photo, which they
/// see. The settings window changes it at once, without its save button. It
/// holds no secret: the support keys are in the keychain.
pub struct HelpersFile;

impl HelpersFile {
    /// The desktop app draws a helper's portrait at most 64 points wide, 128
    /// pixels on a display of double density: a JPEG of 128 pixels fits in
    /// half of 16 KiB. A helper's photo never leaves the desktop app.
    pub const MAXIMUM_PHOTO_LENGTH: usize = 16 * 1024;
    /// The user's photo travels in every `open` of a remote support session,
    /// whose room message must stay small: the support protocol's limit.
    pub const MAXIMUM_USER_PHOTO_LENGTH: usize = 8 * 1024;

    /// The helpers in the file at `path`, in the order they were
    /// added. A missing file holds none.
    pub fn load(path: &Path) -> Result<Vec<HelperRecord>, String> {
        Ok(HelpersFile::load_contents(path)?.helper_records)
    }

    /// The user's own name and photo, or none before they set them.
    pub fn load_user_profile(path: &Path) -> Result<Option<UserProfile>, String> {
        Ok(HelpersFile::load_contents(path)?.user_profile)
    }

    /// Sets the user's own name and photo.
    pub fn set_user_profile(user_profile: UserProfile, path: &Path) -> Result<(), String> {
        HelpersFile::change(path, |helpers_file_contents| {
            helpers_file_contents.user_profile = Some(user_profile);
            Ok(())
        })
    }

    fn load_contents(path: &Path) -> Result<HelpersFileContents, String> {
        let describe = |problem: String| format!("{}: {problem}", path.display());
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                return Ok(HelpersFileContents { user_profile: None, helper_records: Vec::new() });
            }
            Err(error) => return Err(describe(error.to_string())),
        };
        let stored_helpers: StoredHelpers = serde_json::from_str(&text).map_err(|error| describe(error.to_string()))?;
        stored_helpers.into_contents().map_err(describe)
    }

    /// Writes a new file and renames it into place, so that a write cut short
    /// leaves the previous file.
    fn save_contents(helpers_file_contents: &HelpersFileContents, path: &Path) -> Result<(), String> {
        let describe = |error: std::io::Error| format!("{}: {error}", path.display());
        let stored_helpers =
            StoredHelpers::of(helpers_file_contents).map_err(|problem| format!("{}: {problem}", path.display()))?;
        let text =
            serde_json::to_string_pretty(&stored_helpers).map_err(|error| format!("{}: {error}", path.display()))?;
        if let Some(directory) = path.parent() {
            std::fs::create_dir_all(directory).map_err(describe)?;
        }
        let new_path = path.with_extension("json.new");
        std::fs::write(&new_path, text).map_err(describe)?;
        std::fs::rename(&new_path, path).map_err(describe)
    }

    /// Adds `helper_record` after the others: an error, and nothing written,
    /// if it has a photo that loading would refuse.
    pub fn add(helper_record: HelperRecord, path: &Path) -> Result<(), String> {
        HelpersFile::change(path, |helpers_file_contents| {
            helpers_file_contents.helper_records.push(helper_record);
            Ok(())
        })
    }

    /// Gives the helper of `helper_id` `name` and `photo`.
    pub fn edit(helper_id: &HelperId, name: ShownName, photo: Option<Vec<u8>>, path: &Path) -> Result<(), String> {
        HelpersFile::change_record(helper_id, path, |helper_record| {
            helper_record.name = name;
            helper_record.photo = photo;
        })
    }

    /// Removes the helper of `helper_id`. One that is not there
    /// is already removed.
    pub fn remove(helper_id: &HelperId, path: &Path) -> Result<(), String> {
        HelpersFile::change(path, |helpers_file_contents| {
            helpers_file_contents.helper_records.retain(|helper_record| helper_record.id != *helper_id);
            Ok(())
        })
    }

    /// Notes that the helper of `helper_id` received their
    /// support key at `received_at`.
    pub fn record_key_received(helper_id: &HelperId, received_at: SystemTime, path: &Path) -> Result<(), String> {
        HelpersFile::change_record(helper_id, path, |helper_record| {
            helper_record.key_received_at = Some(received_at);
        })
    }

    /// Changes the record of `helper_id` with `change`: an error if
    /// there is none.
    fn change_record(helper_id: &HelperId, path: &Path, change: impl FnOnce(&mut HelperRecord)) -> Result<(), String> {
        HelpersFile::change(path, |helpers_file_contents| {
            let helper_record = helpers_file_contents
                .helper_records
                .iter_mut()
                .find(|helper_record| helper_record.id == *helper_id)
                .ok_or_else(|| format!("{}: no helper {helper_id}", path.display()))?;
            change(helper_record);
            Ok(())
        })
    }

    /// Loads the file at `path`, changes its contents with `change`, and
    /// writes them back, unless `change` fails.
    fn change(path: &Path, change: impl FnOnce(&mut HelpersFileContents) -> Result<(), String>) -> Result<(), String> {
        let mut helpers_file_contents = HelpersFile::load_contents(path)?;
        change(&mut helpers_file_contents)?;
        HelpersFile::save_contents(&helpers_file_contents, path)
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, UNIX_EPOCH};

    use super::*;

    #[test]
    fn a_missing_file_holds_no_helpers() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();

        // Exercise
        let helper_records = HelpersFile::load(&temporary_directory.path().join("helpers.json"));

        // Verify
        assert_eq!(helper_records, Ok(Vec::new()));
    }

    #[test]
    fn a_helper_saved_and_loaded_back_is_identical() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let path = temporary_directory.path().join("cyrano").join("helpers.json");
        let helper_record = HelperRecord {
            id: HelperId::generate().unwrap(),
            name: ShownName::try_from("Andrea".to_string()).unwrap(),
            photo: Some(vec![0xFF, 0xD8, 0xFF, 0xD9]),
            key_received_at: Some(UNIX_EPOCH + Duration::from_secs(1_765_000_000)),
        };

        // Exercise
        HelpersFile::add(helper_record.clone(), &path).unwrap();
        let helper_records = HelpersFile::load(&path);

        // Verify
        assert_eq!(helper_records, Ok(vec![helper_record]));
    }

    #[test]
    fn a_photo_that_is_not_a_jpeg_is_refused() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let path = temporary_directory.path().join("helpers.json");
        std::fs::write(
            &path,
            serde_json::json!({
                "version": 2,
                "helpers": [{
                    "id": "AAAAAAAAAAAAAAAAAAAAAA",
                    "name": "Andrea",
                    "photo": "JVBERg",
                    "keyReceivedAt": null,
                }],
            })
            .to_string(),
        )
        .unwrap();

        // Exercise
        let helper_records = HelpersFile::load(&path);

        // Verify
        assert!(helper_records.is_err_and(|problem| problem.contains("the photo is not a JPEG")));
    }

    #[test]
    fn a_time_the_system_cannot_hold_is_refused() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let path = temporary_directory.path().join("helpers.json");
        std::fs::write(
            &path,
            serde_json::json!({
                "version": 2,
                "helpers": [{
                    "id": "AAAAAAAAAAAAAAAAAAAAAA",
                    "name": "Andrea",
                    "photo": null,
                    "keyReceivedAt": u64::MAX,
                }],
            })
            .to_string(),
        )
        .unwrap();

        // Exercise
        let helper_records = HelpersFile::load(&path);

        // Verify
        assert!(helper_records.is_err_and(|problem| problem.contains("is not a time")));
    }

    #[test]
    fn a_name_with_a_control_character_is_refused() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let path = temporary_directory.path().join("helpers.json");
        std::fs::write(
            &path,
            serde_json::json!({
                "version": 2,
                "helpers": [{
                    "id": "AAAAAAAAAAAAAAAAAAAAAA",
                    "name": "Andrea\n",
                    "photo": null,
                    "keyReceivedAt": null,
                }],
            })
            .to_string(),
        )
        .unwrap();

        // Exercise
        let helper_records = HelpersFile::load(&path);

        // Verify
        assert!(helper_records.is_err_and(|problem| problem.contains("cannot be shown")));
    }

    #[test]
    fn editing_a_helper_changes_their_name_and_photo() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let path = temporary_directory.path().join("helpers.json");
        let helper_id = HelperId::generate().unwrap();
        let helper_record = HelperRecord {
            id: helper_id,
            name: ShownName::try_from("Andrea".to_string()).unwrap(),
            photo: None,
            key_received_at: None,
        };
        HelpersFile::add(helper_record, &path).unwrap();

        // Exercise
        HelpersFile::edit(&helper_id, ShownName::try_from("Goda".to_string()).unwrap(), Some(vec![0xFF, 0xD8]), &path)
            .unwrap();

        // Verify
        let helper_record = &HelpersFile::load(&path).unwrap()[0];
        assert_eq!((helper_record.name.as_str(), helper_record.photo.clone()), ("Goda", Some(vec![0xFF, 0xD8])));
    }

    #[test]
    fn the_users_profile_saved_and_loaded_back_is_identical() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let path = temporary_directory.path().join("helpers.json");
        let user_profile = UserProfile {
            name: ShownName::try_from("Goda".to_string()).unwrap(),
            photo: Some(vec![0xFF, 0xD8, 0xFF, 0xD9]),
        };

        // Exercise
        HelpersFile::set_user_profile(user_profile.clone(), &path).unwrap();

        // Verify
        assert_eq!(HelpersFile::load_user_profile(&path), Ok(Some(user_profile)));
    }

    #[test]
    fn changing_the_helpers_keeps_the_users_profile() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let path = temporary_directory.path().join("helpers.json");
        let user_profile = UserProfile { name: ShownName::try_from("Goda".to_string()).unwrap(), photo: None };
        HelpersFile::set_user_profile(user_profile.clone(), &path).unwrap();
        let helper_record = HelperRecord {
            id: HelperId::generate().unwrap(),
            name: ShownName::try_from("Andrea".to_string()).unwrap(),
            photo: None,
            key_received_at: None,
        };

        // Exercise
        HelpersFile::add(helper_record, &path).unwrap();

        // Verify
        assert_eq!(HelpersFile::load_user_profile(&path), Ok(Some(user_profile)));
    }

    #[test]
    fn a_users_photo_over_its_limit_is_refused() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let path = temporary_directory.path().join("helpers.json");
        let mut photo = vec![0xFF, 0xD8];
        photo.resize(HelpersFile::MAXIMUM_USER_PHOTO_LENGTH + 1, 0);
        let user_profile = UserProfile { name: ShownName::try_from("Goda".to_string()).unwrap(), photo: Some(photo) };

        // Exercise
        let saved = HelpersFile::set_user_profile(user_profile, &path);

        // Verify
        assert!(saved.is_err_and(|problem| problem.contains("the photo is not a JPEG")));
    }

    #[test]
    fn removing_a_helper_keeps_the_others() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let path = temporary_directory.path().join("helpers.json");
        let andrea_id = HelperId::generate().unwrap();
        let marta_id = HelperId::generate().unwrap();
        let helper_records = [(andrea_id, "Andrea"), (marta_id, "Marta")].map(|(id, name)| HelperRecord {
            id,
            name: ShownName::try_from(name.to_string()).unwrap(),
            photo: None,
            key_received_at: None,
        });
        for helper_record in helper_records {
            HelpersFile::add(helper_record, &path).unwrap();
        }

        // Exercise
        HelpersFile::remove(&andrea_id, &path).unwrap();

        // Verify
        let helper_ids: Vec<HelperId> = HelpersFile::load(&path).unwrap().into_iter().map(|record| record.id).collect();
        assert_eq!(helper_ids, vec![marta_id]);
    }

    #[test]
    fn recording_the_key_received_sets_when_the_helper_received_it() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let path = temporary_directory.path().join("helpers.json");
        let helper_id = HelperId::generate().unwrap();
        let helper_record = HelperRecord {
            id: helper_id,
            name: ShownName::try_from("Andrea".to_string()).unwrap(),
            photo: None,
            key_received_at: None,
        };
        HelpersFile::add(helper_record, &path).unwrap();

        // Exercise
        let received_at = UNIX_EPOCH + Duration::from_secs(1_765_100_000);
        HelpersFile::record_key_received(&helper_id, received_at, &path).unwrap();

        // Verify
        assert_eq!(HelpersFile::load(&path).unwrap()[0].key_received_at, Some(received_at));
    }

    #[test]
    fn editing_a_helper_who_is_not_there_is_an_error() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let path = temporary_directory.path().join("helpers.json");

        // Exercise
        let edited = HelpersFile::edit(
            &HelperId::generate().unwrap(),
            ShownName::try_from("Goda".to_string()).unwrap(),
            None,
            &path,
        );

        // Verify
        assert!(edited.is_err());
    }
}
