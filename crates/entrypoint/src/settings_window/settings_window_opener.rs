use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::thread;

use cyrano_ai_support_session::AiSupportSession;
use cyrano_settings::{SettingsPage, SettingsWindowOutcome};
use cyrano_ui::UserInterfaceConfiguration;

use crate::desktop_app_arguments::{SETTINGS_PAGE_ARGUMENT, settings_page_argument};
use crate::desktop_app_configuration::DesktopAppConfiguration;
use crate::diagnostics::log_file::LogFile;
use crate::restart_desktop_app::restart_desktop_app;
use crate::settings_window::run_settings_window_process::run_settings_window_process;

/// Opens the settings window beside the running desktop app, which keeps its tray
/// icon and shortcut, and applies what the window saved once it closes: a
/// new `AiSupportSession`, which takes the place of the running one once no AI support session
/// runs, and the user interface's shortcut and language. When the user asks
/// to restart instead, it starts the desktop app that takes its place, and ends
/// the process.
pub(crate) struct SettingsWindowOpener {
    pub(crate) home: PathBuf,
    pub(crate) ai_support_sessions: Sender<AiSupportSession>,
    pub(crate) user_interface_configurations: Sender<UserInterfaceConfiguration>,
}

impl SettingsWindowOpener {
    /// Opens the window at `settings_page`, in a process of its own, on a
    /// thread of its own. While the window is open, another call brings it
    /// to the front instead.
    pub(crate) fn open(self: &Arc<Self>, settings_page: SettingsPage) {
        let settings_window_opener = Arc::clone(self);
        thread::spawn(move || {
            match run_settings_window_process(settings_page) {
                Ok(Some(SettingsWindowOutcome::Closed)) => settings_window_opener.apply_configuration(),
                Ok(Some(SettingsWindowOutcome::RestartRequested)) => {
                    match restart_desktop_app([
                        SETTINGS_PAGE_ARGUMENT,
                        settings_page_argument(SettingsPage::Permissions),
                    ]) {
                        // The new desktop app waits for this one to end.
                        Ok(()) => {
                            LogFile::finish();
                            std::process::exit(0)
                        }
                        Err(message) => {
                            eprintln!("cyrano: {message}");
                            settings_window_opener.apply_configuration();
                        }
                    }
                }
                Ok(None) => {}
                Err(message) => eprintln!("cyrano: {message}"),
            }
        });
    }

    /// Applies the configuration that the settings window or the setup
    /// wizard saved.
    pub(crate) fn apply_configuration(&self) {
        match DesktopAppConfiguration::load(&self.home) {
            Ok(DesktopAppConfiguration { ai_support_session, user_interface_configuration }) => {
                // `AiSupportSession` and the user interface end only when the
                // program ends.
                let _ = self.ai_support_sessions.send(ai_support_session);
                let _ = self.user_interface_configurations.send(user_interface_configuration);
            }
            Err(message) => {
                eprintln!("cyrano: the saved configuration: {message}; the previous one stays")
            }
        }
    }
}
