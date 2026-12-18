use std::process::Command;

use cyrano_configuration::Shortcut;
use cyrano_settings::{SettingsPage, SettingsWindowOutcome};
use cyrano_ui::{BoundTriggers, unregistered_shortcut};

use crate::desktop_app_arguments::{
    SCREEN_RECORDING_DENIED_TO_DESKTOP_APP_ARGUMENT, SETTINGS_PAGE_ARGUMENT, SETTINGS_WINDOW_ARGUMENT,
    SHORTCUT_BOUND_TRIGGER_ARGUMENT, UNREGISTERED_SHORTCUT_ARGUMENT, settings_page_argument,
};
use crate::diagnostics::log_file::LogFile;
use crate::restart_desktop_app::RESTART_EXIT_CODE;
use crate::settings_window::settings_window_process::SettingsWindowProcess;
use crate::window_capabilities::native_permissions::screen_recording_granted;

/// The process of the settings window that this process opened, while it is
/// open.
static SETTINGS_WINDOW_PROCESS: SettingsWindowProcess = SettingsWindowProcess::new();

/// Runs the settings window in a process of its own, since a process opens
/// windows only once, at `settings_page`, and waits for it to close. The
/// window is told whether the shortcut of this process does not work, and the
/// triggers that the desktop bound it to. Returns
/// how it ended, or `None` when it opened none: while one that it opened is
/// open, it opens no other, and brings that one to the front.
pub(crate) fn run_settings_window_process(
    settings_page: SettingsPage,
) -> Result<Option<SettingsWindowOutcome>, String> {
    let executable = std::env::current_exe().map_err(|error| format!("the desktop app's executable: {error}"))?;
    let mut settings_command = Command::new(executable);
    settings_command.stderr(LogFile::standard_error_for_child());
    settings_command.args([SETTINGS_WINDOW_ARGUMENT, SETTINGS_PAGE_ARGUMENT, settings_page_argument(settings_page)]);
    if !screen_recording_granted() {
        settings_command.arg(SCREEN_RECORDING_DENIED_TO_DESKTOP_APP_ARGUMENT);
    }
    if let Some(unregistered_shortcut) = unregistered_shortcut() {
        let shortcut = Shortcut { modifiers: unregistered_shortcut.mods, code: unregistered_shortcut.key };
        settings_command.args([UNREGISTERED_SHORTCUT_ARGUMENT, &shortcut.to_string()]);
    }
    if let Some(trigger_description) = BoundTriggers::of_the_desktop_app().shortcut {
        settings_command.args([SHORTCUT_BOUND_TRIGGER_ARGUMENT, &trigger_description]);
    }
    let Some(settings_status) = SETTINGS_WINDOW_PROCESS.run_or_bring_to_front(settings_command)? else {
        return Ok(None);
    };
    Ok(Some(if settings_status.code() == Some(i32::from(RESTART_EXIT_CODE)) {
        SettingsWindowOutcome::RestartRequested
    } else {
        SettingsWindowOutcome::Closed
    }))
}
