use std::io::{BufRead, BufReader, IsTerminal};
use std::sync::mpsc::{self, Receiver};
use std::thread;

use cyrano_settings::SettingsWindowRequest;

/// What the desktop app writes on the standard input of the settings window's
/// process to ask it to bring its window to the front: one line.
pub(crate) const BRING_TO_FRONT_REQUEST: &[u8] = b"\n";

/// What the desktop app that started this process asks of the settings
/// window, on its standard input: to come to the front, at each line that it
/// writes there, and to close, at the end of the input, when the desktop app
/// has ended. A terminal there is never read, which would stop a process in
/// the background: it makes no requests.
pub(crate) fn settings_window_requests() -> Receiver<SettingsWindowRequest> {
    let standard_input = std::io::stdin();
    if standard_input.is_terminal() {
        return mpsc::channel().1;
    }
    settings_window_requests_on(BufReader::new(standard_input))
}

/// The requests on `standard_input`, read on a thread of their own: one to
/// come to the front per line, then one to close at the end of the input.
fn settings_window_requests_on(standard_input: impl BufRead + Send + 'static) -> Receiver<SettingsWindowRequest> {
    let (settings_window_request_sender, settings_window_requests) = mpsc::channel();
    thread::spawn(move || {
        for line in standard_input.split(BRING_TO_FRONT_REQUEST[0]) {
            if line.is_err() || settings_window_request_sender.send(SettingsWindowRequest::BringToFront).is_err() {
                return;
            }
        }
        // The window may have closed already: nothing is left to close then.
        let _ = settings_window_request_sender.send(SettingsWindowRequest::Close);
    });
    settings_window_requests
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn each_line_of_the_input_is_one_request_to_come_to_the_front() {
        // Exercise
        let settings_window_requests = settings_window_requests_on(Cursor::new(b"\n\n".to_vec()));

        // Verify
        let requests_to_come_to_the_front = settings_window_requests
            .iter()
            .filter(|settings_window_request| *settings_window_request == SettingsWindowRequest::BringToFront)
            .count();
        assert_eq!(requests_to_come_to_the_front, 2);
    }

    #[test]
    fn the_end_of_the_input_is_a_request_to_close() {
        // Exercise
        let settings_window_requests = settings_window_requests_on(Cursor::new(Vec::new()));

        // Verify
        assert_eq!(settings_window_requests.iter().collect::<Vec<_>>(), vec![SettingsWindowRequest::Close]);
    }
}
