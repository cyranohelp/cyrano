use std::fs::{File, OpenOptions, TryLockError};
use std::io::ErrorKind;
#[cfg(unix)]
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use cyrano_configuration::ConfigurationDirectory;
use cyrano_settings::SettingsPage;
// Windows's own Unix domain sockets, which the standard library does not
// offer there.
#[cfg(windows)]
use uds_windows::{UnixListener, UnixStream};

use crate::settings_window::settings_window_opener::SettingsWindowOpener;

/// How long a desktop app that takes the claim waits, on Windows, for the
/// socket of the one that held it to close.
const SOCKET_RELEASE_TIMEOUT: Duration = Duration::from_secs(2);

/// This process's claim to be the user's one running desktop app: a lock on a file,
/// and the socket on which Cyrano's other processes, such as those that the
/// applications menu starts on Linux, ask it to open the settings window. The
/// claim ends with the process, whose files the system closes, the lock with
/// them.
pub(crate) struct DesktopAppClaim {
    /// Declared first, so that it closes before the lock is released, as
    /// fields drop in order: the desktop app that waits for the lock then
    /// removes the socket and binds its own, which Windows refuses while this
    /// one's handle is open.
    listener: UnixListener,
    _lock_file: File,
}

impl DesktopAppClaim {
    /// Claims to be the running desktop app, or `None` when another process holds
    /// the claim.
    pub(crate) fn try_claim(
        configuration_directory: &ConfigurationDirectory,
    ) -> Result<Option<DesktopAppClaim>, String> {
        let (lock_file, describe) = open_lock_file(configuration_directory)?;
        match lock_file.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => return Ok(None),
            Err(TryLockError::Error(error)) => return Err(describe(error)),
        }
        DesktopAppClaim::listen(configuration_directory, lock_file).map(Some)
    }

    /// Claims to be the running desktop app once the process that holds the claim
    /// has ended, as the desktop app that a restart starts does while the previous
    /// one ends.
    pub(crate) fn claim_when_released(
        configuration_directory: &ConfigurationDirectory,
    ) -> Result<DesktopAppClaim, String> {
        let (lock_file, describe) = open_lock_file(configuration_directory)?;
        lock_file.lock().map_err(describe)?;
        DesktopAppClaim::listen(configuration_directory, lock_file)
    }

    /// Opens the socket of the desktop app that holds `lock_file`, locked.
    fn listen(configuration_directory: &ConfigurationDirectory, lock_file: File) -> Result<DesktopAppClaim, String> {
        let socket_path = configuration_directory.desktop_app_socket();
        let describe = |error: std::io::Error| format!("the desktop app's socket {}: {error}", socket_path.display());
        // Windows closes an ending process's handles in no set order: the
        // socket of the desktop app whose lock was just released may stay
        // open a moment longer, while Windows refuses to remove or bind it,
        // as after a restart.
        let deadline = Instant::now() + SOCKET_RELEASE_TIMEOUT;
        let listener = loop {
            match bind_anew(&socket_path) {
                Err(_) if cfg!(windows) && Instant::now() < deadline => thread::sleep(Duration::from_millis(50)),
                bound => break bound.map_err(describe)?,
            }
        };
        Ok(DesktopAppClaim { _lock_file: lock_file, listener })
    }

    /// Opens the settings window beside the desktop app each time another process
    /// asks, on a thread of its own, which holds the claim until the process
    /// ends.
    pub(crate) fn open_settings_when_asked(self, settings_window_opener: Arc<SettingsWindowOpener>) {
        thread::spawn(move || {
            // The whole claim, which the thread keeps: a closure that named
            // only its listener would take the listener alone, and the lock
            // would be released as this function returns, letting a second
            // desktop app run.
            let desktop_app_claim = self;
            for connection in desktop_app_claim.listener.incoming() {
                match connection {
                    // Opening the settings window is all that another process
                    // asks: connecting asks it.
                    Ok(_connection) => settings_window_opener.open(SettingsPage::default()),
                    Err(error) => eprintln!("cyrano: a connection to the running desktop app: {error}"),
                }
            }
        });
    }

    /// Asks the desktop app that holds the claim to open its settings window.
    pub(crate) fn ask_holder_to_open_settings(configuration_directory: &ConfigurationDirectory) -> Result<(), String> {
        // On Windows this process, which the user just started, may bring a
        // window to the front, and the holder, which runs in the background,
        // may not: this hands it on, for the settings window.
        #[cfg(windows)]
        // SAFETY: a plain grant, which fails harmlessly when this process may
        // not give it.
        unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow(
                windows_sys::Win32::UI::WindowsAndMessaging::ASFW_ANY,
            )
        };
        UnixStream::connect(configuration_directory.desktop_app_socket())
            .map(|_connection| ())
            .map_err(|error| format!("asking the running desktop app to open its settings: {error}"))
    }
}

/// Removes the socket at `socket_path` that a desktop app that ended left
/// behind, as the lock says that it no longer runs, and binds a new one.
fn bind_anew(socket_path: &Path) -> std::io::Result<UnixListener> {
    match std::fs::remove_file(socket_path) {
        Err(error) if error.kind() != ErrorKind::NotFound => return Err(error),
        Ok(()) | Err(_) => {}
    }
    UnixListener::bind(socket_path)
}

/// The lock file, created if missing, and how to describe its errors.
fn open_lock_file(
    configuration_directory: &ConfigurationDirectory,
) -> Result<(File, impl Fn(std::io::Error) -> String), String> {
    let lock_path = configuration_directory.desktop_app_lock_file();
    let describe = move |error: std::io::Error| format!("the desktop app's lock file {}: {error}", lock_path.display());
    let lock_path = configuration_directory.desktop_app_lock_file();
    if let Some(directory) = lock_path.parent() {
        std::fs::create_dir_all(directory).map_err(&describe)?;
    }
    let lock_file = OpenOptions::new().create(true).truncate(false).write(true).open(&lock_path).map_err(&describe)?;
    Ok((lock_file, describe))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::time::Duration;

    #[test]
    fn a_second_claim_fails_while_the_first_is_held() {
        // Setup SUT
        let home = tempfile::tempdir().unwrap();
        let configuration_directory = ConfigurationDirectory::of_home(home.path());
        let _first_claim = DesktopAppClaim::try_claim(&configuration_directory).unwrap().unwrap();

        // Exercise
        let second_claim = DesktopAppClaim::try_claim(&configuration_directory).unwrap();

        // Verify
        assert!(second_claim.is_none());
    }

    #[test]
    fn a_claim_succeeds_once_the_previous_one_is_dropped() {
        // Setup SUT
        let home = tempfile::tempdir().unwrap();
        let configuration_directory = ConfigurationDirectory::of_home(home.path());
        drop(DesktopAppClaim::try_claim(&configuration_directory).unwrap().unwrap());

        // Exercise
        let next_claim = DesktopAppClaim::try_claim(&configuration_directory).unwrap();

        // Verify
        assert!(next_claim.is_some());
    }

    #[test]
    fn a_claim_when_released_succeeds_after_the_holder_drops_its_claim() {
        // Setup SUT
        let home = tempfile::tempdir().unwrap();
        let configuration_directory = ConfigurationDirectory::of_home(home.path());
        let first_claim = DesktopAppClaim::try_claim(&configuration_directory).unwrap().unwrap();
        let waiting_directory = configuration_directory.clone();
        let waiting_claim = thread::spawn(move || DesktopAppClaim::claim_when_released(&waiting_directory).is_ok());

        // Exercise
        drop(first_claim);

        // Verify
        assert!(waiting_claim.join().unwrap());
    }

    #[test]
    fn a_claim_when_released_waits_while_the_holder_keeps_its_claim() {
        // Setup SUT
        let home = tempfile::tempdir().unwrap();
        let configuration_directory = ConfigurationDirectory::of_home(home.path());
        let first_claim = DesktopAppClaim::try_claim(&configuration_directory).unwrap().unwrap();
        let waiting_directory = configuration_directory.clone();
        let (claimed_sender, claimed_receiver) = mpsc::channel();
        thread::spawn(move || {
            let _ = claimed_sender.send(DesktopAppClaim::claim_when_released(&waiting_directory).is_ok());
        });

        // Exercise
        let claimed = claimed_receiver.recv_timeout(Duration::from_millis(300));

        // Verify
        assert_eq!(claimed, Err(mpsc::RecvTimeoutError::Timeout));
        drop(first_claim);
    }

    /// The claim's thread waits for connections for as long as the process
    /// runs: the test leaves it running.
    #[test]
    fn a_second_claim_fails_while_the_first_opens_the_settings_window_when_asked() {
        // Setup SUT
        let home = tempfile::tempdir().unwrap();
        let configuration_directory = ConfigurationDirectory::of_home(home.path());
        let first_claim = DesktopAppClaim::try_claim(&configuration_directory).unwrap().unwrap();
        let settings_window_opener = Arc::new(SettingsWindowOpener {
            home: home.path().to_path_buf(),
            ai_support_sessions: mpsc::channel().0,
            user_interface_configurations: mpsc::channel().0,
        });

        // Exercise
        first_claim.open_settings_when_asked(settings_window_opener);
        let second_claim = DesktopAppClaim::try_claim(&configuration_directory).unwrap();

        // Verify
        assert!(second_claim.is_none());
    }

    #[test]
    fn asking_the_holder_reaches_its_socket() {
        // Setup SUT
        let home = tempfile::tempdir().unwrap();
        let configuration_directory = ConfigurationDirectory::of_home(home.path());
        let desktop_app_claim = DesktopAppClaim::try_claim(&configuration_directory).unwrap().unwrap();

        // Exercise
        DesktopAppClaim::ask_holder_to_open_settings(&configuration_directory).unwrap();

        // Verify
        assert!(desktop_app_claim.listener.accept().is_ok());
    }
}
