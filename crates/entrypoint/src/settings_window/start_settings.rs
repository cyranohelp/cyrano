use std::sync::mpsc;

use cyrano_configuration::ConfigurationDirectory;
use cyrano_settings::{BoundTriggers, SettingsPage, SettingsWindowOutcome};

use crate::desktop_app_arguments::{SETTINGS_PAGE_ARGUMENT, settings_page_argument};
use crate::desktop_app_claim::DesktopAppClaim;
use crate::home::home;
use crate::relaunch::relaunch;
use crate::settings_window::start_settings_window::start_settings_window;

/// Asks the running desktop app to open its settings window, or opens it in this
/// process when no desktop app runs, as when the configuration file stops the
/// desktop app from starting. A restart asked there opens the window alone again.
pub(crate) fn start_settings(settings_page: SettingsPage) -> Result<(), String> {
    let configuration_directory = ConfigurationDirectory::of_home(&home()?);
    match DesktopAppClaim::try_claim(&configuration_directory)? {
        None => DesktopAppClaim::ask_holder_to_open_settings(&configuration_directory),
        Some(desktop_app_claim) => {
            // Released before the window opens, so that a desktop app started
            // meanwhile runs.
            drop(desktop_app_claim);
            // The window is this process's own: its permission is the one
            // shown, no desktop app registered the shortcuts, nor did the
            // desktop bind them for one, and none asks anything of it.
            match start_settings_window(settings_page, false, None, BoundTriggers::default(), mpsc::channel().1)? {
                SettingsWindowOutcome::Closed => Ok(()),
                SettingsWindowOutcome::RestartRequested => {
                    relaunch(&["--settings", SETTINGS_PAGE_ARGUMENT, settings_page_argument(SettingsPage::Permissions)])
                }
            }
        }
    }
}
