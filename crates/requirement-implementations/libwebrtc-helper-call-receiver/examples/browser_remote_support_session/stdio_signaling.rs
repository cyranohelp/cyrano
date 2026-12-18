use std::io::BufRead;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::Duration;

use cyrano_libwebrtc_helper_call_receiver::{RemoteSupportSessionSignaling, SignalFromHelper, SignalToHelper};
use serde::Deserialize;
use serde_json::json;

/// A command of the harness, apart from the signaling.
pub enum HarnessCommand {
    Mute,
    Unmute,
}

/// A line of the standard input.
#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
enum InputLine {
    Answer { sdp: String },
    End,
    Mute,
    Unmute,
}

/// The signaling over the standard input and output.
pub struct StdioSignaling {
    signal_receiver: Receiver<SignalFromHelper>,
}

impl StdioSignaling {
    /// Reads the standard input on a thread of its own, passing the
    /// harness's commands to `command_sender`.
    pub fn start(command_sender: Sender<HarnessCommand>) -> Self {
        let (signal_sender, signal_receiver) = mpsc::channel();
        // The browser's page stands for a helper who has joined.
        let _ = signal_sender.send(SignalFromHelper::Ready);
        thread::spawn(move || {
            for line in std::io::stdin().lock().lines().map_while(Result::ok) {
                let input_line = match serde_json::from_str::<InputLine>(&line) {
                    Ok(input_line) => input_line,
                    Err(error) => {
                        eprintln!("browser_remote_support_session: unreadable input line: {error}");
                        continue;
                    }
                };
                let delivered = match input_line {
                    InputLine::Answer { sdp } => signal_sender.send(SignalFromHelper::Answer { sdp }).is_ok(),
                    InputLine::End => signal_sender.send(SignalFromHelper::End).is_ok(),
                    InputLine::Mute => command_sender.send(HarnessCommand::Mute).is_ok(),
                    InputLine::Unmute => command_sender.send(HarnessCommand::Unmute).is_ok(),
                };
                // The remote support session is over, and nobody reads any more.
                if !delivered {
                    break;
                }
            }
        });
        StdioSignaling { signal_receiver }
    }
}

impl RemoteSupportSessionSignaling for StdioSignaling {
    fn send(&mut self, signal: SignalToHelper) -> Result<(), String> {
        let line = match signal {
            SignalToHelper::Offer { sdp } => json!({ "type": "offer", "sdp": sdp }),
            SignalToHelper::End => json!({ "type": "end" }),
        };
        println!("{line}");
        Ok(())
    }

    fn receive(&mut self, timeout: Duration) -> Result<Option<SignalFromHelper>, String> {
        match self.signal_receiver.recv_timeout(timeout) {
            Ok(signal) => Ok(Some(signal)),
            Err(RecvTimeoutError::Timeout) => Ok(None),
            Err(RecvTimeoutError::Disconnected) => Err("the standard input closed".to_string()),
        }
    }
}
