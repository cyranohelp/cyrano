use std::path::{Path, PathBuf};

/// Only the user may enter the directory: it holds the signed-in account,
/// the helpers' names and photos, the log and the desktop app's socket.
#[cfg(unix)]
const PRIVATE_DIRECTORY_MODE: u32 = 0o700;

/// `~/.config/cyrano`, and on Windows `Cyrano` in the user's Local AppData:
/// the configuration file, the signed-in account, the
/// helpers file, the edited guidance instructions, the memory, the
/// responses awaiting deletion, by default the additional instructions, the
/// running desktop app's lock file and socket, its log, and under Wayland the
/// screen cast portal's restore token.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigurationDirectory {
    path: PathBuf,
}

impl ConfigurationDirectory {
    #[cfg(unix)]
    pub fn of_home(home: &Path) -> ConfigurationDirectory {
        ConfigurationDirectory { path: home.join(".config").join("cyrano") }
    }

    /// `home` is the user's profile, which holds Local AppData in
    /// `AppData\Local`, where no redirection of the user's folders moves it:
    /// unlike the roaming AppData, it stays on this computer, as the memory's
    /// screenshots, the lock file and the socket must.
    #[cfg(windows)]
    pub fn of_home(home: &Path) -> ConfigurationDirectory {
        ConfigurationDirectory { path: home.join("AppData").join("Local").join("Cyrano") }
    }

    /// Makes the directory, with its parents, if it is missing, and lets only
    /// the user enter it, whatever mode it had: every Cyrano process calls it
    /// as it starts, before it writes anything there. The files within keep
    /// the default mode, which the directory's makes unreachable to anyone
    /// else.
    /// On Windows, which gives files no mode, the directory takes the access
    /// list of Local AppData, in the user's profile, which already lets only
    /// the user, the system and the administrators in.
    pub fn make_private(&self) -> Result<(), String> {
        let describe = |error: std::io::Error| format!("the configuration directory {}: {error}", self.path.display());
        std::fs::create_dir_all(&self.path).map_err(describe)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&self.path, std::fs::Permissions::from_mode(PRIVATE_DIRECTORY_MODE))
                .map_err(describe)?;
        }
        Ok(())
    }

    pub fn configuration_file(&self) -> PathBuf {
        self.path.join("config.toml")
    }

    /// Where the signed-in account is kept, with its refresh token.
    pub fn account_file(&self) -> PathBuf {
        self.path.join("account.json")
    }

    /// Where the helpers whom the user has added are kept.
    pub fn helpers_file(&self) -> PathBuf {
        self.path.join("helpers.json")
    }

    pub fn additional_instructions_file(&self) -> PathBuf {
        self.path.join("additional-instructions.md")
    }

    /// Where the guidance instructions are when the user has edited them.
    pub fn guidance_instructions_file(&self) -> PathBuf {
        self.path.join("guidance-instructions.md")
    }

    /// Present from the first start until the setup wizard ends after its
    /// first try: while it is, the desktop app opens the wizard at start.
    pub fn setup_unfinished_file(&self) -> PathBuf {
        self.path.join("setup-unfinished")
    }

    /// Present once the desktop app, run on macOS from /Applications, has
    /// registered its login item, turning start at login on by default: it
    /// does so once, so that a user who switched it off keeps it off.
    pub fn login_item_registered_file(&self) -> PathBuf {
        self.path.join("login-item-registered")
    }

    /// The file that the running desktop app locks, so that only one runs.
    pub fn desktop_app_lock_file(&self) -> PathBuf {
        self.path.join("desktop-app.lock")
    }

    /// Where Cyrano's other processes ask the running desktop app to open the
    /// settings window.
    pub fn desktop_app_socket(&self) -> PathBuf {
        self.path.join("desktop-app.sock")
    }

    /// Where the screen capturer under Wayland keeps the restore token of
    /// the screen cast portal, with which it casts the screen without asking
    /// the user again.
    pub fn screen_cast_restore_token_file(&self) -> PathBuf {
        self.path.join("screen-cast-restore-token")
    }

    /// Where the memory keeps its memory records, one directory each.
    pub fn memory_directory(&self) -> PathBuf {
        self.path.join("memory")
    }

    /// Where the guidance model of OpenAI writes down the responses that
    /// OpenAI keeps until it deletes them, for the next start to delete
    /// those that a quit or a failure left.
    pub fn responses_awaiting_deletion_directory(&self) -> PathBuf {
        self.path.join("responses-awaiting-deletion")
    }

    /// Where the running desktop app logs what it does, for diagnosis.
    pub fn log_file(&self) -> PathBuf {
        self.path.join("cyrano.log")
    }

    /// Where the log of the desktop app that ran before is kept.
    pub fn previous_log_file(&self) -> PathBuf {
        self.path.join("cyrano.previous.log")
    }
}

// Windows gives no directory a mode: the access list of Local AppData keeps
// it the user's.
#[cfg(all(test, unix))]
mod tests {
    use std::fs::Permissions;
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    fn mode(path: &Path) -> u32 {
        std::fs::metadata(path).unwrap().permissions().mode() & 0o777
    }

    #[test]
    fn making_a_missing_directory_private_creates_it_for_the_user_alone() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let configuration_directory = ConfigurationDirectory::of_home(temporary_directory.path());

        // Exercise
        configuration_directory.make_private().unwrap();

        // Verify
        assert_eq!(mode(&temporary_directory.path().join(".config").join("cyrano")), 0o700);
    }

    #[test]
    fn making_a_directory_open_to_others_private_tightens_its_mode() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let path = temporary_directory.path().join(".config").join("cyrano");
        std::fs::create_dir_all(&path).unwrap();
        std::fs::set_permissions(&path, Permissions::from_mode(0o755)).unwrap();
        let configuration_directory = ConfigurationDirectory::of_home(temporary_directory.path());

        // Exercise
        configuration_directory.make_private().unwrap();

        // Verify
        assert_eq!(mode(&path), 0o700);
    }
}
