use std::fs::OpenOptions;
use std::io::{ErrorKind, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;

/// Only the owner may read the file: its token lets the desktop app cast the
/// screen without asking, as the desktop app's own state, not the user's
/// secret.
const PRIVATE_FILE_MODE: u32 = 0o600;

/// The file of the restore token that the screen cast portal gave last, with
/// which the next cast, of this process or of the next one, restores the
/// user's choice without the dialog. A token is worth something only to the
/// app ID that it was given to, and restores one monitor: where the primary
/// display changes, as on a laptop docked and undocked, a cast asks again.
pub(crate) struct RestoreTokenFile {
    pub(crate) path: PathBuf,
}

impl RestoreTokenFile {
    /// The token, or none: without the file, or with one that cannot be
    /// read. The portal then asks the user.
    pub(crate) fn load(&self) -> Option<String> {
        match std::fs::read_to_string(&self.path) {
            Ok(text) => Some(text.trim().to_string()).filter(|restore_token| !restore_token.is_empty()),
            Err(error) if error.kind() == ErrorKind::NotFound => None,
            Err(error) => {
                eprintln!("cyrano: {}: {error}", self.path.display());
                None
            }
        }
    }

    /// Keeps `restore_token`, or forgets the last one if there is none, as
    /// when the user did not ask the portal to remember the choice. A token
    /// that cannot be kept only means that the dialog shows again.
    pub(crate) fn save(&self, restore_token: Option<&str>) {
        let saved = match restore_token {
            Some(restore_token) => self.write(restore_token),
            None => match std::fs::remove_file(&self.path) {
                Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
                removed => removed,
            },
        };
        if let Err(error) = saved {
            eprintln!("cyrano: {}: {error}", self.path.display());
        }
    }

    fn write(&self, restore_token: &str) -> std::io::Result<()> {
        if let Some(directory) = self.path.parent() {
            std::fs::create_dir_all(directory)?;
        }
        let mut file =
            OpenOptions::new().write(true).create(true).truncate(true).mode(PRIVATE_FILE_MODE).open(&self.path)?;
        file.write_all(restore_token.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    #[test]
    fn a_saved_restore_token_loads_back() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let restore_token_file = RestoreTokenFile { path: temporary_directory.path().join("cyrano").join("token") };

        // Exercise
        restore_token_file.save(Some("efe31a6d-7c82-42a1-ba1b-f0ff3b739fd1"));

        // Verify
        assert_eq!(restore_token_file.load(), Some("efe31a6d-7c82-42a1-ba1b-f0ff3b739fd1".to_string()));
    }

    #[test]
    fn saving_no_restore_token_forgets_the_last_one() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let restore_token_file = RestoreTokenFile { path: temporary_directory.path().join("token") };
        restore_token_file.save(Some("efe31a6d-7c82-42a1-ba1b-f0ff3b739fd1"));

        // Exercise
        restore_token_file.save(None);

        // Verify
        assert_eq!(restore_token_file.load(), None);
    }

    #[test]
    fn a_saved_restore_token_is_readable_by_its_owner_only() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let restore_token_file = RestoreTokenFile { path: temporary_directory.path().join("token") };

        // Exercise
        restore_token_file.save(Some("efe31a6d-7c82-42a1-ba1b-f0ff3b739fd1"));

        // Verify
        let mode = std::fs::metadata(&restore_token_file.path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    #[test]
    fn no_file_is_no_restore_token() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let restore_token_file = RestoreTokenFile { path: temporary_directory.path().join("token") };

        // Exercise and verify
        assert_eq!(restore_token_file.load(), None);
    }
}
