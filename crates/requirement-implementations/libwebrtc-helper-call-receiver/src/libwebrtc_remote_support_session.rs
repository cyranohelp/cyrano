use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

use cyrano_ai_support_session::{RemoteSupportSession, RemoteSupportSessionState};

use crate::remote_support_session_state_changes::RemoteSupportSessionStateChanges;
use crate::run_remote_support_session::{SharedRemoteSupportSession, lock, run_remote_support_session};
use crate::{IceServer, RemoteSupportSessionSignaling, ScreenVideoSource};

/// The desktop app's side of one remote support session, with libwebrtc: the offerer, which
/// sends the primary display's video and the microphone, plays the
/// helper's voice on the default output, and receives their pointer. It
/// ends when it is dropped.
pub struct LibwebrtcRemoteSupportSession {
    shared_remote_support_session: SharedRemoteSupportSession,
}

impl LibwebrtcRemoteSupportSession {
    /// Starts the remote support session on a thread of its own, and returns at once: it
    /// opens its signaling with `open_signaling`, which may wait, waits for
    /// the support app that called to join, then gathers ICE candidates, sends the offer
    /// through the signaling, and waits for the answer. It captures the
    /// primary display from `screen_video_source` once the helper has
    /// answered. The microphone opens
    /// once the offer is sent, if `microphone_on` says so, and stays off if
    /// it cannot, the remote support session going on without it. It waits
    /// meanwhile, and cannot connect if the signaling does not open.
    pub fn start(
        open_signaling: impl FnOnce() -> Result<Box<dyn RemoteSupportSessionSignaling>, String> + Send + 'static,
        ice_servers: Vec<IceServer>,
        microphone_on: bool,
        screen_video_source: ScreenVideoSource,
    ) -> Self {
        let shared_remote_support_session = SharedRemoteSupportSession {
            remote_support_session_state: Arc::new(Mutex::new(RemoteSupportSessionState::Connecting)),
            microphone_on: Arc::new(AtomicBool::new(microphone_on)),
            microphone_available: Arc::new(AtomicBool::new(true)),
        };
        let thread_shared_remote_support_session = shared_remote_support_session.clone();
        // The remote support session's thread ends on its own once the remote
        // support session is over; nothing waits for it, so that ending it
        // never blocks `AiSupportSession`.
        thread::spawn(move || {
            let signaling = open_signaling();
            let remote_support_session_state = &thread_shared_remote_support_session.remote_support_session_state;
            // The user ended it while the signaling opened: nothing has been
            // sent yet, so the helper needs no `end`.
            if lock(remote_support_session_state).is_over() {
                return;
            }
            match signaling {
                Ok(signaling) => run_remote_support_session(
                    signaling,
                    &ice_servers,
                    screen_video_source,
                    &thread_shared_remote_support_session,
                ),
                Err(error) => {
                    eprintln!("cyrano: the remote support session cannot connect: {error}");
                    lock(remote_support_session_state).setup_failed();
                }
            }
        });
        LibwebrtcRemoteSupportSession { shared_remote_support_session }
    }
}

impl RemoteSupportSession for LibwebrtcRemoteSupportSession {
    fn state(&self) -> RemoteSupportSessionState {
        *lock(&self.shared_remote_support_session.remote_support_session_state)
    }

    fn set_microphone_on(&self, on: bool) {
        // The remote support session's thread applies it.
        self.shared_remote_support_session.microphone_on.store(on, Ordering::Relaxed);
    }

    fn microphone_available(&self) -> bool {
        self.shared_remote_support_session.microphone_available.load(Ordering::Relaxed)
    }
}

impl Drop for LibwebrtcRemoteSupportSession {
    /// Ends the remote support session: its thread sees it over, tells the
    /// helper and closes.
    fn drop(&mut self) {
        lock(&self.shared_remote_support_session.remote_support_session_state).ended();
    }
}
