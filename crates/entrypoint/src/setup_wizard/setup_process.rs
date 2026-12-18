use std::fs;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};
use std::thread;

use cyrano_configuration::ConfigurationDirectory;
use cyrano_settings::{SetupPage, SetupWizardOutcome};

use crate::desktop_app_arguments::{
    SCREEN_RECORDING_DENIED_TO_DESKTOP_APP_ARGUMENT, SETUP_PAGE_ARGUMENT, SETUP_WIZARD_ARGUMENT, setup_page_argument,
};
use crate::diagnostics::log_file::LogFile;
use crate::restart_desktop_app::{RESTART_EXIT_CODE, restart_desktop_app};
use crate::settings_window::settings_window_opener::SettingsWindowOpener;
use crate::setup_wizard::setup_event::SetupEvent;
#[cfg(target_os = "macos")]
use crate::window_capabilities::macos_start_at_login::MacosStartAtLogin;
use crate::window_capabilities::native_permissions::screen_recording_granted;

/// The line that the setup wizard's process writes to its standard output
/// each time it saves the configuration for the first try.
pub(crate) const CONFIGURATION_READY_LINE: &str = "cyrano: configuration ready";

/// The setup wizard, running in a process of its own, since a process opens
/// windows only once, and so that the desktop app can start beside it for the
/// first try.
pub(crate) struct SetupProcess {
    setup_events: Receiver<SetupEvent>,
}

impl SetupProcess {
    /// Starts the wizard when the setup is unfinished: on the first start,
    /// with no configuration file, and at each start after, until the wizard
    /// ends after its first try. It opens at `setup_page`, as after a
    /// restart, or else on its first page, showing what was saved. On macOS,
    /// it first turns start at login on, its default, once.
    pub(crate) fn start_if_unfinished(
        home: &Path,
        setup_page: Option<SetupPage>,
    ) -> Result<Option<SetupProcess>, String> {
        let configuration_directory = ConfigurationDirectory::of_home(home);
        // Start at login is on by default. macOS starts no app at login until
        // the app registers its login item. Linux's package already starts the
        // desktop app for every user, and a user's own entry that turned it off
        // stays, even when the configuration is new, as after reinstalling the
        // package: it is their choice.
        #[cfg(target_os = "macos")]
        MacosStartAtLogin.register_by_default(&configuration_directory);
        let setup_unfinished_file = configuration_directory.setup_unfinished_file();
        if !configuration_directory.configuration_file().exists() {
            let describe = |error: std::io::Error| format!("marking the setup unfinished: {error}");
            if let Some(directory) = setup_unfinished_file.parent() {
                fs::create_dir_all(directory).map_err(describe)?;
            }
            fs::write(&setup_unfinished_file, "").map_err(describe)?;
        }
        if setup_page.is_none() && !setup_unfinished_file.exists() {
            return Ok(None);
        }
        SetupProcess::start(setup_page.unwrap_or_default()).map(Some)
    }

    /// Starts the wizard at `setup_page`.
    fn start(setup_page: SetupPage) -> Result<SetupProcess, String> {
        let executable = std::env::current_exe().map_err(|error| format!("the desktop app's executable: {error}"))?;
        let mut setup_command = Command::new(executable);
        setup_command
            .args([SETUP_WIZARD_ARGUMENT, SETUP_PAGE_ARGUMENT, setup_page_argument(setup_page)])
            .stdout(Stdio::piped())
            .stderr(LogFile::standard_error_for_child());
        if !screen_recording_granted() {
            setup_command.arg(SCREEN_RECORDING_DENIED_TO_DESKTOP_APP_ARGUMENT);
        }
        let mut setup_child = setup_command.spawn().map_err(|error| format!("the setup wizard: {error}"))?;
        let setup_output = setup_child.stdout.take().expect("the setup wizard's output is piped");
        let (setup_event_sender, setup_events) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(setup_output).lines().map_while(Result::ok) {
                if line == CONFIGURATION_READY_LINE {
                    let _ = setup_event_sender.send(SetupEvent::ConfigurationReady);
                }
            }
            let setup_wizard_outcome = match setup_child.wait() {
                Ok(setup_status) if setup_status.code() == Some(i32::from(RESTART_EXIT_CODE)) => {
                    SetupWizardOutcome::RestartRequested
                }
                Ok(_) => SetupWizardOutcome::Closed,
                Err(error) => {
                    eprintln!("cyrano: the setup wizard: {error}");
                    SetupWizardOutcome::Closed
                }
            };
            let _ = setup_event_sender.send(SetupEvent::Ended(setup_wizard_outcome));
        });
        Ok(SetupProcess { setup_events })
    }

    /// Waits for what the wizard tells next.
    pub(crate) fn next_event(&self) -> SetupEvent {
        // The reading thread sends `Ended` before it ends.
        self.setup_events.recv().unwrap_or(SetupEvent::Ended(SetupWizardOutcome::Closed))
    }

    /// Once the desktop app runs, applies each configuration that the wizard
    /// says is ready, and marks the setup finished when it ends after the
    /// first try; or, when the user asks to
    /// restart, starts the desktop app that takes this one's place, which opens
    /// the wizard on the preferences, and ends the process.
    pub(crate) fn apply_configurations(self, settings_window_opener: Arc<SettingsWindowOpener>) {
        thread::spawn(move || {
            loop {
                match self.next_event() {
                    SetupEvent::ConfigurationReady => settings_window_opener.apply_configuration(),
                    // Everything was saved before the first try, after
                    // which the setup is finished.
                    SetupEvent::Ended(SetupWizardOutcome::Closed) => {
                        let setup_unfinished_file =
                            ConfigurationDirectory::of_home(&settings_window_opener.home).setup_unfinished_file();
                        if let Err(error) = fs::remove_file(setup_unfinished_file) {
                            eprintln!("cyrano: marking the setup finished: {error}");
                        }
                        return;
                    }
                    SetupEvent::Ended(SetupWizardOutcome::RestartRequested) => {
                        restart_to_preferences().unwrap_or_else(|message| eprintln!("cyrano: {message}"));
                        return;
                    }
                }
            }
        });
    }
}

/// Starts the desktop app that takes this one's place, opening the wizard on the
/// preferences, and ends this one: the pages before were done before the
/// restart.
pub(crate) fn restart_to_preferences() -> Result<(), String> {
    restart_desktop_app([SETUP_PAGE_ARGUMENT, setup_page_argument(SetupPage::Preferences)])?;
    // The new desktop app waits for this one to end.
    std::process::exit(0)
}
