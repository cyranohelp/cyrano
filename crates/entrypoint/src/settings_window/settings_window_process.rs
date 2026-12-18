use std::io::Write;
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::settings_window::settings_window_requests::BRING_TO_FRONT_REQUEST;

/// The process of the settings window that this process started, while it
/// runs: this process holds its standard input, on which it asks it to bring
/// its window to the front, and whose end, when this process ends, has it
/// close its window.
pub(crate) struct SettingsWindowProcess {
    standard_input: Mutex<Option<ChildStdin>>,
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
        if let Some(open_standard_input) = standard_input.as_mut() {
            // The window may have just closed, its process ended: then
            // nothing is left to bring to the front.
            if let Err(error) = open_standard_input.write_all(BRING_TO_FRONT_REQUEST) {
                eprintln!("cyrano: asking the settings window to come to the front: {error}");
            }
            return Ok(None);
        }
        let mut settings_child =
            settings_command.stdin(Stdio::piped()).spawn().map_err(|error| format!("the settings window: {error}"))?;
        *standard_input = settings_child.stdin.take();
        Ok(Some(settings_child))
    }

    fn locked_standard_input(&self) -> MutexGuard<'_, Option<ChildStdin>> {
        self.standard_input.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starting_while_the_settings_window_runs_asks_it_to_come_to_the_front_instead() {
        // Setup SUT
        let settings_window_process = SettingsWindowProcess::new();
        let mut first_command = Command::new("sh");
        // Ends with 7 once it reads a request, with 1 at the end of its input.
        first_command.args(["-c", "read request && exit 7"]);
        let mut first_child = settings_window_process.start_or_bring_to_front(first_command).unwrap().unwrap();

        // Exercise
        let second_child = settings_window_process.start_or_bring_to_front(Command::new("false")).unwrap();

        // Verify
        assert!(second_child.is_none());
        drop(settings_window_process);
        assert_eq!(first_child.wait().unwrap().code(), Some(7));
    }

    #[test]
    fn running_after_the_settings_window_ended_starts_a_new_one() {
        // Setup SUT
        let settings_window_process = SettingsWindowProcess::new();
        settings_window_process.run_or_bring_to_front(Command::new("true")).unwrap();

        // Exercise
        let mut second_command = Command::new("sh");
        second_command.args(["-c", "exit 3"]);
        let second_status = settings_window_process.run_or_bring_to_front(second_command).unwrap();

        // Verify
        assert_eq!(second_status.and_then(|status| status.code()), Some(3));
    }
}
