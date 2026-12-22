use std::fs::OpenOptions;
use std::io::{ErrorKind, Write};
#[cfg(unix)]
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::CloudError;

/// Only the owner may read the file: its refresh token signs in for a year.
/// On Windows, which gives files no mode, the file takes the access list of
/// the user's Local AppData, which already lets only the user, the system
/// and the administrators in.
#[cfg(unix)]
const PRIVATE_FILE_MODE: u32 = 0o600;

/// The signed-in account, as kept in `account.json`: no file, no account.
/// A file that only its owner reads, and not the system keychain, where the
/// provider keys and the support keys are: the install tests run the release
/// build with a stored refresh token in a clean container, which has no
/// keychain, and a keychain there would be set up for the tests alone. On
/// Linux the keychain would add little: every program of the user's session
/// reads an unlocked one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct StoredAccount {
    pub(crate) email: String,
    pub(crate) refresh_token: String,
}

impl StoredAccount {
    /// The account in the file at `path`, or `None` without the file.
    pub(crate) fn load(path: &Path) -> Result<Option<StoredAccount>, CloudError> {
        let describe = |error: String| CloudError::Other(format!("{}: {error}", path.display()));
        match std::fs::read_to_string(path) {
            Ok(text) => serde_json::from_str(&text).map(Some).map_err(|error| describe(error.to_string())),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(describe(error.to_string())),
        }
    }

    /// Writes the file at `path`, readable only by its owner, and creates its
    /// directory.
    pub(crate) fn save(&self, path: &Path) -> Result<(), CloudError> {
        let describe = |error: std::io::Error| CloudError::Other(format!("{}: {error}", path.display()));
        let text = serde_json::to_string_pretty(self).map_err(|error| CloudError::Other(error.to_string()))?;
        if let Some(directory) = path.parent() {
            std::fs::create_dir_all(directory).map_err(describe)?;
        }
        let mut open_options = OpenOptions::new();
        open_options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        open_options.mode(PRIVATE_FILE_MODE);
        let mut file = open_options.open(path).map_err(describe)?;
        // The mode applies only to a new file; an existing one keeps its own.
        #[cfg(unix)]
        file.set_permissions(std::fs::Permissions::from_mode(PRIVATE_FILE_MODE)).map_err(describe)?;
        file.write_all(text.as_bytes()).map_err(describe)
    }

    /// Deletes the file at `path`, if there is one.
    pub(crate) fn delete(path: &Path) -> Result<(), CloudError> {
        match std::fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(error) => Err(CloudError::Other(format!("{}: {error}", path.display()))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_account_loads_back_identical() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let path = temporary_directory.path().join("cyrano").join("account.json");
        let stored_account =
            StoredAccount { email: "maria@example.com".to_string(), refresh_token: "refresh-token".to_string() };

        // Exercise
        stored_account.save(&path).unwrap();
        let loaded_account = StoredAccount::load(&path);

        // Verify
        assert_eq!(loaded_account, Ok(Some(stored_account)));
    }

    // Windows gives no file a mode: the access list of the user's Local
    // AppData keeps the account theirs.
    #[cfg(unix)]
    #[test]
    fn a_saved_account_is_readable_only_by_its_owner() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let path = temporary_directory.path().join("account.json");
        let stored_account =
            StoredAccount { email: "maria@example.com".to_string(), refresh_token: "refresh-token".to_string() };

        // Exercise
        stored_account.save(&path).unwrap();

        // Verify
        assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
    }

    #[test]
    fn without_the_file_there_is_no_account() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();

        // Exercise
        let loaded_account = StoredAccount::load(&temporary_directory.path().join("account.json"));

        // Verify
        assert_eq!(loaded_account, Ok(None));
    }
}
