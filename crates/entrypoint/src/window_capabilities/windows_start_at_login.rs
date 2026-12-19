use std::io::ErrorKind;
use std::time::{SystemTime, UNIX_EPOCH};

use cyrano_settings::{StartAtLogin, StartAtLoginProblem};
use winreg::enums::{HKEY_CURRENT_USER, KEY_SET_VALUE, REG_BINARY};
use winreg::{RegKey, RegValue};

/// The key whose values Windows runs at the user's login.
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// The key where Windows's own settings of the startup apps, and the Task
/// Manager's, switch each value of the run key on and off.
const STARTUP_APPROVED_RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
/// The name of the desktop app's value in both keys, which the setup program
/// writes in the run key.
const VALUE_NAME: &str = "Cyrano";

/// The first byte of the approval that switches the desktop app off. The
/// startup apps of Windows's Settings switch an app off by setting the
/// lowest bit of that byte, with the time, and on by clearing it: an absent
/// approval, or 0, becomes 1, and 2 becomes 3. The desktop app writes what
/// Settings writes for an app without an approval.
const SWITCHED_OFF_FLAGS: u8 = 0x01;
/// The bit that says that a startup app is off, whatever the other bits.
const SWITCHED_OFF_BIT: u8 = 0x01;
/// Seconds from 1601, where Windows's file times start, to 1970.
const SECONDS_FROM_1601_TO_1970: u64 = 11_644_473_600;

/// Start at login on Windows: the desktop app's value in the user's run key,
/// which the setup program writes, and which the startup apps of Windows's
/// settings switch off and on with an approval of the same name, as the
/// switch of the settings window does. An approval that is absent leaves it
/// on. The approval is the user's, not the setup program's: it survives
/// removing and reinstalling the desktop app, which then stays off for that
/// user.
pub(crate) struct WindowsStartAtLogin {
    /// The run key's path under the current user's key.
    run_key: String,
    /// The approvals' key's path under the current user's key.
    startup_approved_key: String,
}

impl WindowsStartAtLogin {
    pub(crate) fn of_current_user() -> WindowsStartAtLogin {
        WindowsStartAtLogin::of_keys(RUN_KEY, STARTUP_APPROVED_RUN_KEY)
    }

    fn of_keys(run_key: &str, startup_approved_key: &str) -> WindowsStartAtLogin {
        WindowsStartAtLogin { run_key: run_key.to_string(), startup_approved_key: startup_approved_key.to_string() }
    }

    /// Whether the run key holds the desktop app's value.
    fn has_run_value(&self) -> Result<bool, String> {
        let run_value = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(&self.run_key)
            .and_then(|run_key| run_key.get_raw_value(VALUE_NAME));
        match run_value {
            Ok(_) => Ok(true),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
            Err(error) => Err(describe(&self.run_key, &error)),
        }
    }

    /// Whether the startup apps of Windows's settings switched the desktop
    /// app off.
    fn switched_off(&self) -> Result<bool, String> {
        let approval = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(&self.startup_approved_key)
            .and_then(|startup_approved_key| startup_approved_key.get_raw_value(VALUE_NAME));
        match approval {
            Ok(approval) => Ok(approval.bytes.first().is_some_and(|flags| flags & SWITCHED_OFF_BIT != 0)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
            Err(error) => Err(describe(&self.startup_approved_key, &error)),
        }
    }
}

impl StartAtLogin for WindowsStartAtLogin {
    fn is_enabled(&self) -> Result<bool, String> {
        Ok(self.has_run_value()? && !self.switched_off()?)
    }

    fn set_enabled(&self, enabled: bool) -> Result<(), StartAtLoginProblem> {
        if !self.has_run_value().map_err(StartAtLoginProblem::Other)? {
            // Without the run key's value, nothing starts the desktop app at
            // login already, and nothing can.
            return if enabled { Err(StartAtLoginProblem::NoRunValue) } else { Ok(()) };
        }
        let current_user = RegKey::predef(HKEY_CURRENT_USER);
        let changed = if enabled {
            match current_user
                .open_subkey_with_flags(&self.startup_approved_key, KEY_SET_VALUE)
                .and_then(|startup_approved_key| startup_approved_key.delete_value(VALUE_NAME))
            {
                Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
                deleted => deleted,
            }
        } else {
            let approval =
                RegValue { bytes: switched_off_approval(SystemTime::now()).to_vec().into(), vtype: REG_BINARY };
            current_user
                .create_subkey(&self.startup_approved_key)
                .and_then(|(startup_approved_key, _)| startup_approved_key.set_raw_value(VALUE_NAME, &approval))
        };
        changed.map_err(|error| StartAtLoginProblem::Other(describe(&self.startup_approved_key, &error)))
    }
}

fn describe(key: &str, error: &std::io::Error) -> String {
    format!(r"HKEY_CURRENT_USER\{key}\{VALUE_NAME}: {error}")
}

/// The approval that switches a startup app off at `time`, as Windows's
/// settings write it: the flag in four bytes, then the time as a file time,
/// in 100 ns from 1601, little-endian.
fn switched_off_approval(time: SystemTime) -> [u8; 12] {
    let since_1970 = time.duration_since(UNIX_EPOCH).unwrap_or_default();
    let file_time = (u128::from(since_1970.as_secs() + SECONDS_FROM_1601_TO_1970) * 10_000_000
        + u128::from(since_1970.subsec_nanos() / 100)) as u64;
    let mut approval = [0u8; 12];
    approval[0] = SWITCHED_OFF_FLAGS;
    approval[4..].copy_from_slice(&file_time.to_le_bytes());
    approval
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::window_capabilities::temporary_registry_key::TemporaryRegistryKey;

    /// The start at login of the run key and the approvals under
    /// `temporary_registry_key`.
    fn start_at_login_under(temporary_registry_key: &TemporaryRegistryKey) -> WindowsStartAtLogin {
        WindowsStartAtLogin::of_keys(
            &temporary_registry_key.subkey_path("Run"),
            &temporary_registry_key.subkey_path(r"StartupApproved\Run"),
        )
    }

    /// Writes `text` as the desktop app's value of the key at `key_path`.
    fn set_string(key_path: &str, text: &str) {
        let (key, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(key_path).unwrap();
        key.set_value(VALUE_NAME, &text).unwrap();
    }

    /// Writes `bytes` as the desktop app's binary value of the key at
    /// `key_path`.
    fn set_binary(key_path: &str, bytes: &[u8]) {
        let (key, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(key_path).unwrap();
        key.set_raw_value(VALUE_NAME, &RegValue { bytes: bytes.to_vec().into(), vtype: REG_BINARY }).unwrap();
    }

    #[test]
    fn without_the_run_value_the_desktop_app_does_not_start_at_login() {
        // Setup SUT
        let temporary_registry_key = TemporaryRegistryKey::new();
        let windows_start_at_login = start_at_login_under(&temporary_registry_key);

        // Exercise
        let enabled = windows_start_at_login.is_enabled();

        // Verify
        assert_eq!(enabled, Ok(false));
    }

    #[test]
    fn the_setup_programs_run_value_alone_starts_the_desktop_app_at_login() {
        // Setup SUT
        let temporary_registry_key = TemporaryRegistryKey::new();
        set_string(
            &temporary_registry_key.subkey_path("Run"),
            r#""C:\Users\anna\AppData\Local\Programs\Cyrano\Cyrano.exe""#,
        );
        let windows_start_at_login = start_at_login_under(&temporary_registry_key);

        // Exercise
        let enabled = windows_start_at_login.is_enabled();

        // Verify
        assert_eq!(enabled, Ok(true));
    }

    #[test]
    fn a_run_value_switched_off_in_windows_settings_does_not_start_the_desktop_app_at_login() {
        // Setup SUT
        let temporary_registry_key = TemporaryRegistryKey::new();
        set_string(&temporary_registry_key.subkey_path("Run"), "Cyrano.exe");
        set_binary(
            &temporary_registry_key.subkey_path(r"StartupApproved\Run"),
            &[0x01, 0, 0, 0, 0x10, 0x5E, 0x3C, 0x8B, 0x21, 0x6A, 0xDB, 0x01],
        );
        let windows_start_at_login = start_at_login_under(&temporary_registry_key);

        // Exercise
        let enabled = windows_start_at_login.is_enabled();

        // Verify
        assert_eq!(enabled, Ok(false));
    }

    #[test]
    fn a_run_value_switched_back_on_in_windows_settings_starts_the_desktop_app_at_login() {
        // Setup SUT
        let temporary_registry_key = TemporaryRegistryKey::new();
        set_string(&temporary_registry_key.subkey_path("Run"), "Cyrano.exe");
        set_binary(
            &temporary_registry_key.subkey_path(r"StartupApproved\Run"),
            &[0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        );
        let windows_start_at_login = start_at_login_under(&temporary_registry_key);

        // Exercise
        let enabled = windows_start_at_login.is_enabled();

        // Verify
        assert_eq!(enabled, Ok(true));
    }

    #[test]
    fn turning_start_at_login_off_switches_the_run_value_off() {
        // Setup SUT
        let temporary_registry_key = TemporaryRegistryKey::new();
        set_string(&temporary_registry_key.subkey_path("Run"), "Cyrano.exe");
        let windows_start_at_login = start_at_login_under(&temporary_registry_key);

        // Exercise
        windows_start_at_login.set_enabled(false).unwrap();

        // Verify
        assert_eq!(windows_start_at_login.is_enabled(), Ok(false));
    }

    #[test]
    fn turning_start_at_login_off_keeps_the_setup_programs_run_value() {
        // Setup SUT
        let temporary_registry_key = TemporaryRegistryKey::new();
        set_string(&temporary_registry_key.subkey_path("Run"), "Cyrano.exe");
        let windows_start_at_login = start_at_login_under(&temporary_registry_key);

        // Exercise
        windows_start_at_login.set_enabled(false).unwrap();

        // Verify
        assert_eq!(windows_start_at_login.has_run_value(), Ok(true));
    }

    #[test]
    fn turning_start_at_login_on_switches_back_on_a_run_value_switched_off_in_windows_settings() {
        // Setup SUT
        let temporary_registry_key = TemporaryRegistryKey::new();
        set_string(&temporary_registry_key.subkey_path("Run"), "Cyrano.exe");
        set_binary(
            &temporary_registry_key.subkey_path(r"StartupApproved\Run"),
            &[0x03, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        );
        let windows_start_at_login = start_at_login_under(&temporary_registry_key);

        // Exercise
        windows_start_at_login.set_enabled(true).unwrap();

        // Verify
        assert_eq!(windows_start_at_login.is_enabled(), Ok(true));
    }

    #[test]
    fn turning_start_at_login_on_without_the_run_value_says_that_none_runs_the_desktop_app() {
        // Setup SUT
        let temporary_registry_key = TemporaryRegistryKey::new();
        let windows_start_at_login = start_at_login_under(&temporary_registry_key);

        // Exercise
        let turned_on = windows_start_at_login.set_enabled(true);

        // Verify
        assert_eq!(turned_on, Err(StartAtLoginProblem::NoRunValue));
    }

    #[test]
    fn the_approval_that_switches_an_app_off_holds_its_flag_then_its_time_as_a_file_time() {
        // Exercise
        let approval = switched_off_approval(UNIX_EPOCH);

        // Verify
        let file_time = SECONDS_FROM_1601_TO_1970 * 10_000_000;
        let mut expected = [0u8; 12];
        expected[0] = 0x01;
        expected[4..].copy_from_slice(&file_time.to_le_bytes());
        assert_eq!(approval, expected);
    }
}
