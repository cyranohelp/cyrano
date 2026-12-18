use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use cyrano_settings::{StartAtLogin, StartAtLoginProblem};

/// The name of the autostart entry that the package installs, and of the
/// user's own entry that overrides it.
const AUTOSTART_ENTRY_NAME: &str = "cyrano.desktop";

/// The group of a desktop entry's keys.
const DESKTOP_ENTRY_GROUP: &str = "[Desktop Entry]";

/// Start at login on Linux, through the XDG autostart entries. The package
/// installs one in `/etc/xdg/autostart` for every user, as a conffile. A user
/// turns it off with an entry of the same name in their own configuration
/// directory that says `Hidden=true`, which the XDG Autostart specification
/// reads as the entry being deleted, as XFCE's own session settings write it.
/// The user's entry is theirs, not the package's: it survives removing and
/// reinstalling the package, which then stays off for that user. A user who
/// installed the desktop app by hand may have their own entry and no
/// package's.
pub(crate) struct XdgStartAtLogin {
    /// `autostart/cyrano.desktop` in `$XDG_CONFIG_HOME`.
    user_autostart_entry: PathBuf,
    /// `autostart/cyrano.desktop` in each of `$XDG_CONFIG_DIRS`, the most
    /// important first.
    system_autostart_entries: Vec<PathBuf>,
}

impl XdgStartAtLogin {
    /// The entries where the environment puts the configuration directories,
    /// as the XDG Base Directory specification says, for the user at `home`.
    #[cfg(target_os = "linux")]
    pub(crate) fn of_environment(home: &Path) -> XdgStartAtLogin {
        XdgStartAtLogin::of_directories(
            &user_configuration_directory(std::env::var_os("XDG_CONFIG_HOME"), home),
            &system_configuration_directories(std::env::var_os("XDG_CONFIG_DIRS")),
        )
    }

    fn of_directories(
        user_configuration_directory: &Path,
        system_configuration_directories: &[PathBuf],
    ) -> XdgStartAtLogin {
        let autostart_entry =
            |configuration_directory: &Path| configuration_directory.join("autostart").join(AUTOSTART_ENTRY_NAME);
        XdgStartAtLogin {
            user_autostart_entry: autostart_entry(user_configuration_directory),
            system_autostart_entries: system_configuration_directories
                .iter()
                .map(|directory| autostart_entry(directory))
                .collect(),
        }
    }

    /// The first system entry that exists, as the session reads it.
    fn system_autostart_entry(&self) -> Result<Option<String>, String> {
        for system_autostart_entry in &self.system_autostart_entries {
            if let Some(entry) = read_entry(system_autostart_entry)? {
                return Ok(Some(entry));
            }
        }
        Ok(None)
    }
}

impl StartAtLogin for XdgStartAtLogin {
    fn is_enabled(&self) -> Result<bool, String> {
        // The user's entry overrides the system's, whatever it says.
        let autostart_entry = match read_entry(&self.user_autostart_entry)? {
            Some(user_autostart_entry) => Some(user_autostart_entry),
            None => self.system_autostart_entry()?,
        };
        Ok(autostart_entry.is_some_and(|autostart_entry| !is_hidden(&autostart_entry)))
    }

    fn set_enabled(&self, enabled: bool) -> Result<(), StartAtLoginProblem> {
        let user_autostart_entry = read_entry(&self.user_autostart_entry).map_err(StartAtLoginProblem::Other)?;
        let system_autostart_entry = self.system_autostart_entry().map_err(StartAtLoginProblem::Other)?;
        if enabled {
            self.enable(user_autostart_entry, system_autostart_entry)
        } else {
            self.disable(user_autostart_entry.or(system_autostart_entry)).map_err(StartAtLoginProblem::Other)
        }
    }
}

impl XdgStartAtLogin {
    /// Hides the entry in effect, the user's own or else the system's, with
    /// a copy in the user's directory, as XFCE's session settings write one,
    /// so that they list it by its name, switched off. Without any entry,
    /// nothing starts the desktop app at login already.
    fn disable(&self, autostart_entry: Option<String>) -> Result<(), String> {
        match autostart_entry {
            Some(autostart_entry) => self.write_user_autostart_entry(&with_hidden_key(&autostart_entry, true)),
            None => Ok(()),
        }
    }

    /// Shows again the user's own entry, one that runs a command other than
    /// the system entry's, with `Hidden=false`. Otherwise removes the user's
    /// entry, a copy of the system's, perhaps of an older package, or one
    /// that runs nothing, so that the system's starts the desktop app, as the
    /// package updates it. A system entry that an administrator hid is shown
    /// for this user alone, with a copy that says `Hidden=false`; with no
    /// system entry that runs a command, nothing would start it.
    fn enable(
        &self,
        user_autostart_entry: Option<String>,
        system_autostart_entry: Option<String>,
    ) -> Result<(), StartAtLoginProblem> {
        let user_autostart_entry = user_autostart_entry.filter(|user_autostart_entry| {
            command(user_autostart_entry)
                .is_some_and(|user_command| system_autostart_entry.as_deref().and_then(command) != Some(user_command))
        });
        match (user_autostart_entry, system_autostart_entry) {
            (Some(user_autostart_entry), _) => self
                .write_user_autostart_entry(&with_hidden_key(&user_autostart_entry, false))
                .map_err(StartAtLoginProblem::Other),
            (None, Some(system_autostart_entry)) if command(&system_autostart_entry).is_some() => {
                if is_hidden(&system_autostart_entry) {
                    return self
                        .write_user_autostart_entry(&with_hidden_key(&system_autostart_entry, false))
                        .map_err(StartAtLoginProblem::Other);
                }
                match fs::remove_file(&self.user_autostart_entry) {
                    Err(error) if error.kind() != ErrorKind::NotFound => {
                        Err(StartAtLoginProblem::Other(format!("{}: {error}", self.user_autostart_entry.display())))
                    }
                    Ok(()) | Err(_) => Ok(()),
                }
            }
            (None, Some(_) | None) => Err(StartAtLoginProblem::NoAutostartEntry),
        }
    }

    fn write_user_autostart_entry(&self, autostart_entry: &str) -> Result<(), String> {
        let describe = |error: std::io::Error| format!("{}: {error}", self.user_autostart_entry.display());
        if let Some(autostart_directory) = self.user_autostart_entry.parent() {
            fs::create_dir_all(autostart_directory).map_err(describe)?;
        }
        fs::write(&self.user_autostart_entry, autostart_entry).map_err(describe)
    }
}

/// `$XDG_CONFIG_HOME`, or `~/.config` when it is unset, empty or relative,
/// which the specification says to ignore.
fn user_configuration_directory(xdg_config_home: Option<OsString>, home: &Path) -> PathBuf {
    xdg_config_home
        .map(PathBuf::from)
        .filter(|directory| directory.is_absolute())
        .unwrap_or_else(|| home.join(".config"))
}

/// The absolute directories of `$XDG_CONFIG_DIRS`, or `/etc/xdg` when there
/// are none.
fn system_configuration_directories(xdg_config_dirs: Option<OsString>) -> Vec<PathBuf> {
    let directories: Vec<PathBuf> = xdg_config_dirs
        .map(|xdg_config_dirs| {
            std::env::split_paths(&xdg_config_dirs).filter(|directory| directory.is_absolute()).collect()
        })
        .unwrap_or_default();
    if directories.is_empty() { vec![PathBuf::from("/etc/xdg")] } else { directories }
}

/// The entry at `entry_path`, or `None` when there is none.
fn read_entry(entry_path: &Path) -> Result<Option<String>, String> {
    match fs::read_to_string(entry_path) {
        Ok(entry) => Ok(Some(entry)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("{}: {error}", entry_path.display())),
    }
}

/// The value of each key of the `[Desktop Entry]` group of `entry`.
fn desktop_entry_keys(entry: &str) -> impl Iterator<Item = (&str, &str)> {
    let mut in_desktop_entry_group = false;
    entry.lines().filter_map(move |line| {
        let line = line.trim();
        if line.starts_with('[') {
            in_desktop_entry_group = line == DESKTOP_ENTRY_GROUP;
            return None;
        }
        let (key, value) = line.split_once('=')?;
        in_desktop_entry_group.then(|| (key.trim(), value.trim()))
    })
}

fn is_hidden(entry: &str) -> bool {
    desktop_entry_keys(entry).any(|(key, value)| key == "Hidden" && value == "true")
}

/// The command that `entry` runs at login, if any.
fn command(entry: &str) -> Option<&str> {
    desktop_entry_keys(entry).find(|(key, value)| *key == "Exec" && !value.is_empty()).map(|(_, value)| value)
}

/// `entry` with `Hidden=` `hidden` at the top of its `[Desktop Entry]` group,
/// in place of any other `Hidden` key; or, when `entry` has no such group,
/// that group with that key alone.
fn with_hidden_key(entry: &str, hidden: bool) -> String {
    let hidden_line = format!("Hidden={hidden}\n");
    let mut changed_entry = String::new();
    let mut in_desktop_entry_group = false;
    let mut has_desktop_entry_group = false;
    for line in entry.lines() {
        let trimmed_line = line.trim();
        if trimmed_line.starts_with('[') {
            in_desktop_entry_group = trimmed_line == DESKTOP_ENTRY_GROUP;
        } else if in_desktop_entry_group && trimmed_line.split_once('=').is_some_and(|(key, _)| key.trim() == "Hidden")
        {
            continue;
        }
        changed_entry.push_str(line);
        changed_entry.push('\n');
        if in_desktop_entry_group && !has_desktop_entry_group {
            has_desktop_entry_group = true;
            changed_entry.push_str(&hidden_line);
        }
    }
    if !has_desktop_entry_group {
        changed_entry = format!("{DESKTOP_ENTRY_GROUP}\n{hidden_line}");
    }
    changed_entry
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Writes `entry` at `entry_path`, making its directory.
    fn write_entry(entry_path: &Path, entry: &str) {
        fs::create_dir_all(entry_path.parent().unwrap()).unwrap();
        fs::write(entry_path, entry).unwrap();
    }

    #[test]
    fn the_package_entry_alone_starts_the_desktop_app_at_login() {
        // Setup SUT
        let directories = tempfile::tempdir().unwrap();
        let system_directory = directories.path().join("etc-xdg");
        write_entry(
            &system_directory.join("autostart/cyrano.desktop"),
            "[Desktop Entry]\nType=Application\nName=Cyrano\nExec=cyrano\n",
        );
        let xdg_start_at_login =
            XdgStartAtLogin::of_directories(&directories.path().join("config"), &[system_directory]);

        // Exercise
        let enabled = xdg_start_at_login.is_enabled();

        // Verify
        assert_eq!(enabled, Ok(true));
    }

    #[test]
    fn without_any_entry_the_desktop_app_does_not_start_at_login() {
        // Setup SUT
        let directories = tempfile::tempdir().unwrap();
        let xdg_start_at_login =
            XdgStartAtLogin::of_directories(&directories.path().join("config"), &[directories.path().join("etc-xdg")]);

        // Exercise
        let enabled = xdg_start_at_login.is_enabled();

        // Verify
        assert_eq!(enabled, Ok(false));
    }

    #[test]
    fn a_user_entry_that_xfce_switched_back_on_starts_the_desktop_app_at_login() {
        // Setup SUT
        let directories = tempfile::tempdir().unwrap();
        let user_directory = directories.path().join("config");
        write_entry(
            &user_directory.join("autostart/cyrano.desktop"),
            "[Desktop Entry]\nType=Application\nName=Cyrano\nExec=cyrano\nHidden=false\n",
        );
        let xdg_start_at_login =
            XdgStartAtLogin::of_directories(&user_directory, &[directories.path().join("etc-xdg")]);

        // Exercise
        let enabled = xdg_start_at_login.is_enabled();

        // Verify
        assert_eq!(enabled, Ok(true));
    }

    #[test]
    fn turning_start_at_login_off_hides_the_package_entry() {
        // Setup SUT
        let directories = tempfile::tempdir().unwrap();
        let system_directory = directories.path().join("etc-xdg");
        write_entry(
            &system_directory.join("autostart/cyrano.desktop"),
            "[Desktop Entry]\nType=Application\nName=Cyrano\nExec=cyrano\n",
        );
        let xdg_start_at_login =
            XdgStartAtLogin::of_directories(&directories.path().join("config"), &[system_directory]);

        // Exercise
        xdg_start_at_login.set_enabled(false).unwrap();

        // Verify
        assert_eq!(xdg_start_at_login.is_enabled(), Ok(false));
    }

    #[test]
    fn turning_start_at_login_off_writes_a_hidden_copy_of_the_package_entry_in_the_user_directory() {
        // Setup SUT
        let directories = tempfile::tempdir().unwrap();
        let user_directory = directories.path().join("config");
        let system_directory = directories.path().join("etc-xdg");
        write_entry(
            &system_directory.join("autostart/cyrano.desktop"),
            "[Desktop Entry]\nType=Application\nName=Cyrano\nHidden=false\nExec=cyrano\n",
        );
        let xdg_start_at_login = XdgStartAtLogin::of_directories(&user_directory, &[system_directory]);

        // Exercise
        xdg_start_at_login.set_enabled(false).unwrap();

        // Verify
        let user_entry = fs::read_to_string(user_directory.join("autostart/cyrano.desktop")).unwrap();
        assert_eq!(user_entry, "[Desktop Entry]\nHidden=true\nType=Application\nName=Cyrano\nExec=cyrano\n");
    }

    #[test]
    fn turning_start_at_login_off_hides_the_user_entry_in_place_of_the_package_entry() {
        // Setup SUT
        let directories = tempfile::tempdir().unwrap();
        let user_directory = directories.path().join("config");
        let system_directory = directories.path().join("etc-xdg");
        write_entry(
            &system_directory.join("autostart/cyrano.desktop"),
            "[Desktop Entry]\nType=Application\nName=Cyrano\nExec=cyrano\n",
        );
        write_entry(
            &user_directory.join("autostart/cyrano.desktop"),
            "[Desktop Entry]\nType=Application\nName=Cyrano\nExec=cyrano --verbose\n",
        );
        let xdg_start_at_login = XdgStartAtLogin::of_directories(&user_directory, &[system_directory]);

        // Exercise
        xdg_start_at_login.set_enabled(false).unwrap();

        // Verify
        let user_entry = fs::read_to_string(user_directory.join("autostart/cyrano.desktop")).unwrap();
        assert_eq!(user_entry, "[Desktop Entry]\nHidden=true\nType=Application\nName=Cyrano\nExec=cyrano --verbose\n");
    }

    #[test]
    fn turning_start_at_login_off_without_any_entry_writes_none() {
        // Setup SUT
        let directories = tempfile::tempdir().unwrap();
        let user_directory = directories.path().join("config");
        let xdg_start_at_login =
            XdgStartAtLogin::of_directories(&user_directory, &[directories.path().join("etc-xdg")]);

        // Exercise
        xdg_start_at_login.set_enabled(false).unwrap();

        // Verify
        assert!(!user_directory.join("autostart/cyrano.desktop").exists());
    }

    #[test]
    fn turning_start_at_login_on_removes_the_hidden_copy_of_the_package_entry() {
        // Setup SUT
        let directories = tempfile::tempdir().unwrap();
        let user_directory = directories.path().join("config");
        let system_directory = directories.path().join("etc-xdg");
        write_entry(
            &system_directory.join("autostart/cyrano.desktop"),
            "[Desktop Entry]\nType=Application\nName=Cyrano\nExec=cyrano\n",
        );
        write_entry(
            &user_directory.join("autostart/cyrano.desktop"),
            "[Desktop Entry]\nHidden=true\nType=Application\nName=Cyrano\nExec=cyrano\n",
        );
        let xdg_start_at_login = XdgStartAtLogin::of_directories(&user_directory, &[system_directory]);

        // Exercise
        xdg_start_at_login.set_enabled(true).unwrap();

        // Verify
        assert!(!user_directory.join("autostart/cyrano.desktop").exists());
    }

    #[test]
    fn turning_start_at_login_on_removes_the_hidden_copy_of_an_older_package_entry() {
        // Setup SUT
        let directories = tempfile::tempdir().unwrap();
        let user_directory = directories.path().join("config");
        let system_directory = directories.path().join("etc-xdg");
        write_entry(
            &system_directory.join("autostart/cyrano.desktop"),
            "[Desktop Entry]\nType=Application\nName=Cyrano\nComment[fr]=Vous montre où cliquer\nExec=cyrano\n",
        );
        write_entry(
            &user_directory.join("autostart/cyrano.desktop"),
            "[Desktop Entry]\nHidden=true\nType=Application\nName=Cyrano\nExec=cyrano\n",
        );
        let xdg_start_at_login = XdgStartAtLogin::of_directories(&user_directory, &[system_directory]);

        // Exercise
        xdg_start_at_login.set_enabled(true).unwrap();

        // Verify
        assert!(!user_directory.join("autostart/cyrano.desktop").exists());
    }

    #[test]
    fn turning_start_at_login_on_removes_a_user_entry_that_runs_no_command() {
        // Setup SUT
        let directories = tempfile::tempdir().unwrap();
        let user_directory = directories.path().join("config");
        let system_directory = directories.path().join("etc-xdg");
        write_entry(
            &system_directory.join("autostart/cyrano.desktop"),
            "[Desktop Entry]\nType=Application\nName=Cyrano\nExec=cyrano\n",
        );
        write_entry(&user_directory.join("autostart/cyrano.desktop"), "[Desktop Entry]\nHidden=true\n");
        let xdg_start_at_login = XdgStartAtLogin::of_directories(&user_directory, &[system_directory]);

        // Exercise
        xdg_start_at_login.set_enabled(true).unwrap();

        // Verify
        assert!(!user_directory.join("autostart/cyrano.desktop").exists());
    }

    #[test]
    fn turning_start_at_login_on_shows_a_package_entry_that_an_administrator_hid_for_the_user() {
        // Setup SUT
        let directories = tempfile::tempdir().unwrap();
        let user_directory = directories.path().join("config");
        let system_directory = directories.path().join("etc-xdg");
        write_entry(
            &system_directory.join("autostart/cyrano.desktop"),
            "[Desktop Entry]\nType=Application\nName=Cyrano\nExec=cyrano\nHidden=true\n",
        );
        let xdg_start_at_login = XdgStartAtLogin::of_directories(&user_directory, &[system_directory]);

        // Exercise
        xdg_start_at_login.set_enabled(true).unwrap();

        // Verify
        let user_entry = fs::read_to_string(user_directory.join("autostart/cyrano.desktop")).unwrap();
        assert_eq!(user_entry, "[Desktop Entry]\nHidden=false\nType=Application\nName=Cyrano\nExec=cyrano\n");
    }

    #[test]
    fn turning_start_at_login_on_with_a_package_entry_that_runs_no_command_is_an_error() {
        // Setup SUT
        let directories = tempfile::tempdir().unwrap();
        let system_directory = directories.path().join("etc-xdg");
        write_entry(
            &system_directory.join("autostart/cyrano.desktop"),
            "[Desktop Entry]\nType=Application\nName=Cyrano\n",
        );
        let xdg_start_at_login =
            XdgStartAtLogin::of_directories(&directories.path().join("config"), &[system_directory]);

        // Exercise
        let turned_on = xdg_start_at_login.set_enabled(true);

        // Verify
        assert_eq!(turned_on, Err(StartAtLoginProblem::NoAutostartEntry));
    }

    #[test]
    fn turning_start_at_login_on_with_only_the_package_entry_succeeds() {
        // Setup SUT
        let directories = tempfile::tempdir().unwrap();
        let system_directory = directories.path().join("etc-xdg");
        write_entry(
            &system_directory.join("autostart/cyrano.desktop"),
            "[Desktop Entry]\nType=Application\nName=Cyrano\nExec=cyrano\n",
        );
        let xdg_start_at_login =
            XdgStartAtLogin::of_directories(&directories.path().join("config"), &[system_directory]);

        // Exercise
        let turned_on = xdg_start_at_login.set_enabled(true);

        // Verify
        assert_eq!(turned_on, Ok(()));
    }

    #[test]
    fn turning_start_at_login_on_shows_again_the_user_entry_of_an_installation_by_hand() {
        // Setup SUT
        let directories = tempfile::tempdir().unwrap();
        let user_directory = directories.path().join("config");
        write_entry(
            &user_directory.join("autostart/cyrano.desktop"),
            "[Desktop Entry]\nType=Application\nName=Cyrano\nHidden=true\nExec=/home/anna/.local/bin/cyrano\n",
        );
        let xdg_start_at_login =
            XdgStartAtLogin::of_directories(&user_directory, &[directories.path().join("etc-xdg")]);

        // Exercise
        xdg_start_at_login.set_enabled(true).unwrap();

        // Verify
        let user_entry = fs::read_to_string(user_directory.join("autostart/cyrano.desktop")).unwrap();
        assert_eq!(
            user_entry,
            "[Desktop Entry]\nHidden=false\nType=Application\nName=Cyrano\nExec=/home/anna/.local/bin/cyrano\n"
        );
    }

    #[test]
    fn a_user_entry_switched_off_then_on_beside_the_package_entry_is_kept() {
        // Setup SUT
        let directories = tempfile::tempdir().unwrap();
        let user_directory = directories.path().join("config");
        let system_directory = directories.path().join("etc-xdg");
        write_entry(
            &system_directory.join("autostart/cyrano.desktop"),
            "[Desktop Entry]\nType=Application\nName=Cyrano\nExec=cyrano\n",
        );
        write_entry(
            &user_directory.join("autostart/cyrano.desktop"),
            "[Desktop Entry]\nType=Application\nName=Cyrano\nExec=cyrano --verbose\n",
        );
        let xdg_start_at_login = XdgStartAtLogin::of_directories(&user_directory, &[system_directory]);

        // Exercise
        xdg_start_at_login.set_enabled(false).unwrap();
        xdg_start_at_login.set_enabled(true).unwrap();

        // Verify
        let user_entry = fs::read_to_string(user_directory.join("autostart/cyrano.desktop")).unwrap();
        assert_eq!(user_entry, "[Desktop Entry]\nHidden=false\nType=Application\nName=Cyrano\nExec=cyrano --verbose\n");
    }

    #[test]
    fn turning_start_at_login_on_without_any_entry_that_runs_cyrano_is_an_error() {
        // Setup SUT
        let directories = tempfile::tempdir().unwrap();
        let user_directory = directories.path().join("config");
        write_entry(&user_directory.join("autostart/cyrano.desktop"), "[Desktop Entry]\nHidden=true\n");
        let xdg_start_at_login =
            XdgStartAtLogin::of_directories(&user_directory, &[directories.path().join("etc-xdg")]);

        // Exercise
        let turned_on = xdg_start_at_login.set_enabled(true);

        // Verify
        assert_eq!(turned_on, Err(StartAtLoginProblem::NoAutostartEntry));
    }

    #[test]
    fn a_hidden_key_of_another_group_does_not_hide_the_entry() {
        // Exercise
        let entry_hidden = is_hidden("[Desktop Entry]\nName=Cyrano\n[Desktop Action Settings]\nHidden=true\n");

        // Verify
        assert!(!entry_hidden);
    }

    #[test]
    fn xdg_config_home_holds_the_user_configuration_directory() {
        // Exercise
        let directory =
            user_configuration_directory(Some(OsString::from("/home/anna/settings")), Path::new("/home/anna"));

        // Verify
        assert_eq!(directory, PathBuf::from("/home/anna/settings"));
    }

    #[test]
    fn a_relative_xdg_config_home_is_ignored_for_dot_config() {
        // Exercise
        let directory = user_configuration_directory(Some(OsString::from("settings")), Path::new("/home/anna"));

        // Verify
        assert_eq!(directory, PathBuf::from("/home/anna/.config"));
    }

    #[test]
    fn without_xdg_config_dirs_the_system_configuration_directory_is_etc_xdg() {
        // Exercise
        let directories = system_configuration_directories(None);

        // Verify
        assert_eq!(directories, vec![PathBuf::from("/etc/xdg")]);
    }

    #[test]
    fn xdg_config_dirs_lists_the_system_configuration_directories_in_order() {
        // Exercise
        let directories = system_configuration_directories(Some(OsString::from("/etc/xdg/xdg-xubuntu:/etc/xdg")));

        // Verify
        assert_eq!(directories, vec![PathBuf::from("/etc/xdg/xdg-xubuntu"), PathBuf::from("/etc/xdg")]);
    }
}
