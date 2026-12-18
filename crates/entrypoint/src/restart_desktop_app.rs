use crate::desktop_app_arguments::RESTARTED_ARGUMENT;
use crate::relaunch::relaunch;

/// The settings window's and the setup wizard's processes end with this code
/// when the user asks to restart Cyrano. It is `EX_TEMPFAIL`, which no panic
/// or failure gives.
pub(crate) const RESTART_EXIT_CODE: u8 = 75;

/// Starts the desktop app that takes this one's place, as the settings window
/// and the setup wizard ask after screen recording is granted in the
/// system's settings, which the system tells a process only when it starts.
/// The new desktop app waits for this one to end, which the caller then does,
/// and opens the window that `window_arguments` name: the settings window's
/// permissions page, or the setup wizard's next page.
pub(crate) fn restart_desktop_app(window_arguments: [&str; 2]) -> Result<(), String> {
    relaunch(&[RESTARTED_ARGUMENT, window_arguments[0], window_arguments[1]])
}
