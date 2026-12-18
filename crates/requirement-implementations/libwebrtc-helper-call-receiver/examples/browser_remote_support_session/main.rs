//! A remote support session with a browser, by hand: a development tool that checks
//! that the desktop app's side of a remote support session works with a real support app's
//! browser. Not a test: the QA never runs it. `drive.mjs`, beside it, runs it
//! against `support-app.html` in Playwright's Chromium; see there.
//!
//! The signaling is this process's standard input and output, one JSON
//! object a line. It writes the signals to the helper (`offer`, `end`)
//! and each new state of the remote support session (`state`); it reads the helper's
//! signals (`answer`, `end`) and commands of its own (`mute`, `unmute`). It
//! sends the primary display, which needs the
//! permission to record the screen on macOS, and the real microphone unless
//! started with `--muted`, and plays the helper's voice on the default
//! output.

mod stderr_logger;
mod stdio_signaling;

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use cyrano_ai_support_session::{RemoteSupportSession, RemoteSupportSessionState};
use cyrano_libwebrtc_helper_call_receiver::{IceServer, LibwebrtcRemoteSupportSession, ScreenVideoSource};
use serde_json::json;

use crate::stdio_signaling::{HarnessCommand, StdioSignaling};

/// How often the remote support session's state is read. A state is printed
/// when it changes, but for the helper's voice level, which changes all the
/// time: only whether the helper is heard is.
const STATE_POLL_INTERVAL: Duration = Duration::from_millis(20);

/// How long the remote support session's thread has to tell the helper and close,
/// once the remote support session is over.
const CLOSING_TIME: Duration = Duration::from_secs(1);

fn main() {
    stderr_logger::install();
    let (command_sender, command_receiver) = mpsc::channel();
    let signaling = StdioSignaling::start(command_sender);
    // Starting muted keeps libwebrtc from opening the microphone, which
    // waits for as long as macOS asks for the permission: for a process
    // that nobody granted it, run from an agent's shell.
    let microphone_on = !std::env::args().any(|argument| argument == "--muted");
    let remote_support_session = LibwebrtcRemoteSupportSession::start(
        move || Ok(Box::new(signaling)),
        IceServer::default_stun_servers(),
        microphone_on,
        // On X11 and macOS, where the example is run.
        ScreenVideoSource::LibwebrtcCapturer,
    );
    let mut last_state_line = None;
    loop {
        while let Ok(command) = command_receiver.try_recv() {
            match command {
                HarnessCommand::Mute => remote_support_session.set_microphone_on(false),
                HarnessCommand::Unmute => remote_support_session.set_microphone_on(true),
            }
        }
        let state = remote_support_session.state();
        let state_line = state_line(state);
        if last_state_line.as_ref() != Some(&state_line) {
            println!("{state_line}");
            last_state_line = Some(state_line);
        }
        match state {
            RemoteSupportSessionState::Connecting | RemoteSupportSessionState::Connected { .. } => {
                thread::sleep(STATE_POLL_INTERVAL)
            }
            RemoteSupportSessionState::NotConnected | RemoteSupportSessionState::Ended => break,
        }
    }
    drop(remote_support_session);
    thread::sleep(CLOSING_TIME);
}

fn state_line(state: RemoteSupportSessionState) -> serde_json::Value {
    match state {
        RemoteSupportSessionState::Connecting => json!({ "type": "state", "state": "connecting" }),
        RemoteSupportSessionState::Connected { pointer, helper_voice } => json!({
            "type": "state",
            "state": "connected",
            "pointer": pointer.map(|pixel_rect| json!({
                "x": pixel_rect.x,
                "y": pixel_rect.y,
                "width": pixel_rect.width,
                "height": pixel_rect.height,
            })),
            "helperMicrophoneOn": helper_voice.microphone_on,
            "helperHeard": helper_voice.level > 0.0,
        }),
        RemoteSupportSessionState::NotConnected => json!({ "type": "state", "state": "notConnected" }),
        RemoteSupportSessionState::Ended => json!({ "type": "state", "state": "ended" }),
    }
}
