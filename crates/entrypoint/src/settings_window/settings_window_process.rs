use std::io::Write;
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::settings_window::settings_window_requests::BRING_TO_FRONT_REQUEST;

/// The process of the settings window that this process started, while it
/// runs: this process holds its standard input, on which it asks it to bring
/// its window to the front, and whose end, when this process ends, has it
/// close its window.
pub(crate) struct SettingsWindowProcess {
    /// The running process's standard input, and its ID.
    standard_input: Mutex<Option<(ChildStdin, u32)>>,
}

impl SettingsWindowProcess {
    pub(crate) const fn new() -> SettingsWindowProcess {
        SettingsWindowProcess { standard_input: Mutex::new(None) }
    }

    /// Runs `settings_command` and waits for it to end, or, while the one
    /// that it started runs, asks that one to bring its window to the front
    /// and returns `None`.
    pub(crate) fn run_or_bring_to_front(&self, settings_command: Command) -> Result<Option<ExitStatus>, String> {
        let Some(mut settings_child) = self.start_or_bring_to_front(settings_command)? else {
            return Ok(None);
        };
        let settings_status = settings_child.wait();
        *self.locked_standard_input() = None;
        settings_status.map(Some).map_err(|error| format!("the settings window: {error}"))
    }

    fn start_or_bring_to_front(&self, mut settings_command: Command) -> Result<Option<Child>, String> {
        let mut standard_input = self.locked_standard_input();
        if let Some((open_standard_input, process_id)) = standard_input.as_mut() {
            allow_to_come_to_the_front(*process_id);
            // The window may have just closed, its process ended: then
            // nothing is left to bring to the front.
            if let Err(error) = open_standard_input.write_all(BRING_TO_FRONT_REQUEST) {
                eprintln!("cyrano: asking the settings window to come to the front: {error}");
            }
            return Ok(None);
        }
        let mut settings_child =
            settings_command.stdin(Stdio::piped()).spawn().map_err(|error| format!("the settings window: {error}"))?;
        *standard_input =
            settings_child.stdin.take().map(|child_standard_input| (child_standard_input, settings_child.id()));
        Ok(Some(settings_child))
    }

    fn locked_standard_input(&self) -> MutexGuard<'_, Option<(ChildStdin, u32)>> {
        self.standard_input.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Lets the process of `process_id` bring its window to the front: Windows
/// lets only the process in front, or the one that the user's input last
/// went to, as the tray menu's, hand that on. A second start of Cyrano hands
/// it to this process first (see `DesktopAppClaim`).
#[cfg(windows)]
fn allow_to_come_to_the_front(process_id: u32) {
    // SAFETY: a plain grant to another process, which fails harmlessly when
    // this one may not give it.
    unsafe { windows_sys::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow(process_id) };
}

/// Elsewhere a window comes to the front when it asks.
#[cfg(not(windows))]
fn allow_to_come_to_the_front(_process_id: u32) {}

#[cfg(test)]
mod tests {
    use super::*;

    /// A command that ends with `code` once it reads a line of its input, and
    /// with 1 at the end of its input.
    fn exits_after_a_line_with(code: u8) -> Command {
        #[cfg(unix)]
        let (program, arguments) = ("sh", ["-c".to_string(), format!("read request && exit {code}")]);
        #[cfg(windows)]
        let (program, arguments) = (
            "powershell",
            ["-Command".to_string(), format!("if ($null -ne [Console]::In.ReadLine()) {{ exit {code} }}; exit 1")],
        );
        let mut command = Command::new(program);
        command.args(arguments);
        command
    }

    /// A command that ends at once with `code`.
    fn exits_with(code: u8) -> Command {
        #[cfg(unix)]
        let (program, arguments) = ("sh", ["-c".to_string(), format!("exit {code}")]);
        #[cfg(windows)]
        let (program, arguments) = ("cmd", ["/C".to_string(), format!("exit {code}")]);
        let mut command = Command::new(program);
        command.args(arguments);
        command
    }

    #[test]
    fn starting_while_the_settings_window_runs_asks_it_to_come_to_the_front_instead() {
        // Setup SUT
        let settings_window_process = SettingsWindowProcess::new();
        let mut first_child =
            settings_window_process.start_or_bring_to_front(exits_after_a_line_with(7)).unwrap().unwrap();

        // Exercise
        let second_child = settings_window_process.start_or_bring_to_front(exits_with(1)).unwrap();

        // Verify
        assert!(second_child.is_none());
        drop(settings_window_process);
        assert_eq!(first_child.wait().unwrap().code(), Some(7));
    }

    #[test]
    fn running_after_the_settings_window_ended_starts_a_new_one() {
        // Setup SUT
        let settings_window_process = SettingsWindowProcess::new();
        settings_window_process.run_or_bring_to_front(exits_with(0)).unwrap();

        // Exercise
        let second_status = settings_window_process.run_or_bring_to_front(exits_with(3)).unwrap();

        // Verify
        assert_eq!(second_status.and_then(|status| status.code()), Some(3));
    }
}
