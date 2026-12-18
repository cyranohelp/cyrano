use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use cyrano_ai_support_session::RemoteSupportSessionState;

use crate::remote_support_session_peer::RemoteSupportSessionPeer;
use crate::remote_support_session_state_changes::RemoteSupportSessionStateChanges;
use crate::screen_video::screen_video_capture::{ScreenVideoCapture, ScreenshotSize};
use crate::{IceServer, RemoteSupportSessionSignaling, ScreenVideoSource, SignalFromHelper, SignalToHelper};

/// How long the support app that made the helper call has to join the remote
/// support session that answers it: it joins as soon as the `open` reaches it,
/// so a longer wait means that it cannot.
const JOIN_TIMEOUT: Duration = Duration::from_secs(30);

/// How long a helper's support app has to answer the offer, as the
/// support protocol says.
const ANSWER_TIMEOUT: Duration = Duration::from_secs(60);

/// The longest the remote support session waits before it notices that it should end.
const POLL_INTERVAL: Duration = Duration::from_millis(100);

/// What a remote support session shares between its own thread and the
/// `RemoteSupportSession` that `AiSupportSession` holds. The user ends it by
/// setting its state to `Ended`.
#[derive(Clone)]
pub(crate) struct SharedRemoteSupportSession {
    pub(crate) remote_support_session_state: Arc<Mutex<RemoteSupportSessionState>>,
    /// Whether the user wants the microphone on: turned off by the remote
    /// support session's thread when it could not open.
    pub(crate) microphone_on: Arc<AtomicBool>,
    /// Whether the microphone opened the last time it was turned on, or has
    /// yet to be tried.
    pub(crate) microphone_available: Arc<AtomicBool>,
}

/// Runs one remote support session on the current thread, from waiting for the
/// support app that called to join until either side ends it.
pub(crate) fn run_remote_support_session(
    mut signaling: Box<dyn RemoteSupportSessionSignaling>,
    ice_servers: &[IceServer],
    screen_video_source: ScreenVideoSource,
    shared_remote_support_session: &SharedRemoteSupportSession,
) {
    // The peer connection opens once the support app joins, and the offer's
    // candidates are fresh then; the microphone opens once the offer is
    // sent.
    if !wait_for_join(signaling.as_mut(), JOIN_TIMEOUT, shared_remote_support_session) {
        return;
    }
    let screenshot_size: ScreenshotSize = Arc::new(Mutex::new(None));
    let remote_support_session_peer = match RemoteSupportSessionPeer::open(
        ice_servers,
        &shared_remote_support_session.remote_support_session_state,
        &screenshot_size,
    ) {
        Ok(remote_support_session_peer) => remote_support_session_peer,
        Err(error) => {
            eprintln!("cyrano: remote support session: the peer connection did not open: {error}");
            lock(&shared_remote_support_session.remote_support_session_state).setup_failed();
            // The helper may have been told of the remote support session already.
            let _ = signaling.send(SignalToHelper::End);
            return;
        }
    };
    let offer_sent =
        match remote_support_session_peer.offer(&shared_remote_support_session.remote_support_session_state) {
            Ok(Some(offer_sdp)) => signaling.send(SignalToHelper::Offer { sdp: offer_sdp }),
            Ok(None) => Ok(()),
            Err(error) => Err(format!("the offer failed: {error}")),
        };
    if let Err(error) = offer_sent {
        eprintln!("cyrano: remote support session: {error}");
        lock(&shared_remote_support_session.remote_support_session_state).setup_failed();
    }
    let exchange_end = exchange_signals(
        signaling.as_mut(),
        &remote_support_session_peer,
        &screenshot_size,
        screen_video_source,
        shared_remote_support_session,
    );
    // The screen and the microphone stop first: telling the helper may wait
    // for the relay server, and the helper learns it from the peer
    // connection too.
    drop(exchange_end.screen_video_capture);
    remote_support_session_peer.close();
    if exchange_end.helper_to_tell {
        let _ = signaling.send(SignalToHelper::End);
    }
}

/// How the exchange of signals ended.
struct ExchangeEnd {
    /// The screen's capture, which runs from the answer on.
    screen_video_capture: Option<ScreenVideoCapture>,
    /// Whether the helper is still to be told that the remote support
    /// session is over: not when they ended it, nor once the signaling has
    /// failed.
    helper_to_tell: bool,
}

/// Applies the helper's answer and waits until the remote support session is over.
fn exchange_signals(
    signaling: &mut dyn RemoteSupportSessionSignaling,
    remote_support_session_peer: &RemoteSupportSessionPeer,
    screenshot_size: &ScreenshotSize,
    screen_video_source: ScreenVideoSource,
    shared_remote_support_session: &SharedRemoteSupportSession,
) -> ExchangeEnd {
    let offer_sent_at = Instant::now();
    let mut answer_received = false;
    let mut screen_video_capture = None;
    // None once the signaling has failed: the media may still flow.
    let mut open_signaling = Some(signaling);
    loop {
        remote_support_session_peer.apply_microphone_on(
            &shared_remote_support_session.microphone_on,
            &shared_remote_support_session.microphone_available,
        );
        remote_support_session_peer.tell_user_microphone();
        if let Some(helper_voice_level) = remote_support_session_peer.helper_voice_level() {
            lock(&shared_remote_support_session.remote_support_session_state)
                .helper_voice_level_changed(helper_voice_level);
        }
        if lock(&shared_remote_support_session.remote_support_session_state).is_over() {
            return ExchangeEnd { screen_video_capture, helper_to_tell: open_signaling.is_some() };
        }
        let Some(signaling) = open_signaling.as_deref_mut() else {
            thread::sleep(POLL_INTERVAL);
            continue;
        };
        match signaling.receive(POLL_INTERVAL) {
            Ok(Some(SignalFromHelper::Answer { sdp })) => {
                // A second answer, from a confused support app, changes nothing.
                if answer_received {
                    continue;
                }
                answer_received = true;
                if let Err(error) = remote_support_session_peer.apply_answer(&sdp) {
                    eprintln!("cyrano: remote support session: the answer was refused: {error}");
                    lock(&shared_remote_support_session.remote_support_session_state).setup_failed();
                    continue;
                }
                screen_video_capture = Some(ScreenVideoCapture::start(
                    screen_video_source.clone(),
                    remote_support_session_peer.video_source(),
                    Arc::clone(screenshot_size),
                ));
            }
            Ok(Some(SignalFromHelper::End)) => {
                lock(&shared_remote_support_session.remote_support_session_state).ended();
                return ExchangeEnd { screen_video_capture, helper_to_tell: false };
            }
            // A second ready, from a confused support app, changes nothing.
            Ok(Some(SignalFromHelper::Ready)) => {}
            Ok(None) => {
                // The support app that was ready is gone, or cannot answer.
                if !answer_received && offer_sent_at.elapsed() >= ANSWER_TIMEOUT {
                    lock(&shared_remote_support_session.remote_support_session_state).setup_failed();
                }
            }
            Err(error) => {
                eprintln!("cyrano: remote support session: the signaling failed: {error}");
                lock(&shared_remote_support_session.remote_support_session_state).setup_failed();
                open_signaling = None;
            }
        }
    }
}

/// Waits for the support app that called to join, at most `join_timeout`:
/// whether it joined. Otherwise the remote support session is over, and the
/// helper told, unless they ended it.
fn wait_for_join(
    signaling: &mut dyn RemoteSupportSessionSignaling,
    join_timeout: Duration,
    shared_remote_support_session: &SharedRemoteSupportSession,
) -> bool {
    let remote_support_session_state = &shared_remote_support_session.remote_support_session_state;
    let waiting_since = Instant::now();
    loop {
        // Only the user ends a remote support session before the support app
        // joins it.
        if lock(remote_support_session_state).is_over() {
            let _ = signaling.send(SignalToHelper::End);
            return false;
        }
        if waiting_since.elapsed() >= join_timeout {
            lock(remote_support_session_state).setup_failed();
            let _ = signaling.send(SignalToHelper::End);
            return false;
        }
        match signaling.receive(POLL_INTERVAL) {
            Ok(Some(SignalFromHelper::Ready)) => return true,
            Ok(Some(SignalFromHelper::End)) => {
                lock(remote_support_session_state).ended();
                return false;
            }
            // No answer can come before the offer.
            Ok(Some(SignalFromHelper::Answer { .. }) | None) => {}
            Err(error) => {
                eprintln!("cyrano: remote support session: the signaling failed: {error}");
                lock(remote_support_session_state).setup_failed();
                return false;
            }
        }
    }
}

pub(crate) fn lock(
    remote_support_session_state: &Mutex<RemoteSupportSessionState>,
) -> MutexGuard<'_, RemoteSupportSessionState> {
    remote_support_session_state.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;

    use super::*;

    /// Signaling that receives the signals its test scripts, then none, and
    /// records the signals sent.
    struct ScriptedSignaling {
        signals_from_helper: VecDeque<Result<Option<SignalFromHelper>, String>>,
        signals_to_helper: Arc<Mutex<Vec<SignalToHelper>>>,
    }

    impl RemoteSupportSessionSignaling for ScriptedSignaling {
        fn send(&mut self, signal: SignalToHelper) -> Result<(), String> {
            lock_signals(&self.signals_to_helper).push(signal);
            Ok(())
        }

        fn receive(&mut self, _timeout: Duration) -> Result<Option<SignalFromHelper>, String> {
            self.signals_from_helper.pop_front().unwrap_or(Ok(None))
        }
    }

    fn lock_signals(signals_to_helper: &Mutex<Vec<SignalToHelper>>) -> std::sync::MutexGuard<'_, Vec<SignalToHelper>> {
        signals_to_helper.lock().unwrap()
    }

    #[test]
    fn a_support_app_that_does_not_join_in_time_leaves_the_remote_support_session_not_connected() {
        // Setup mocks
        let mut scripted_signaling =
            ScriptedSignaling { signals_from_helper: VecDeque::new(), signals_to_helper: Arc::default() };

        // Setup SUT
        let shared_remote_support_session = SharedRemoteSupportSession {
            remote_support_session_state: Arc::new(Mutex::new(RemoteSupportSessionState::Connecting)),
            microphone_on: Arc::new(AtomicBool::new(true)),
            microphone_available: Arc::new(AtomicBool::new(true)),
        };

        // Exercise
        wait_for_join(&mut scripted_signaling, Duration::from_millis(20), &shared_remote_support_session);

        // Verify
        assert_eq!(
            *lock(&shared_remote_support_session.remote_support_session_state),
            RemoteSupportSessionState::NotConnected
        );
    }

    #[test]
    fn a_support_app_that_does_not_join_in_time_is_told_that_the_remote_support_session_ended() {
        // Setup mocks
        let signals_to_helper = Arc::new(Mutex::new(Vec::new()));
        let mut scripted_signaling = ScriptedSignaling {
            signals_from_helper: VecDeque::new(),
            signals_to_helper: Arc::clone(&signals_to_helper),
        };

        // Setup SUT
        let shared_remote_support_session = SharedRemoteSupportSession {
            remote_support_session_state: Arc::new(Mutex::new(RemoteSupportSessionState::Connecting)),
            microphone_on: Arc::new(AtomicBool::new(true)),
            microphone_available: Arc::new(AtomicBool::new(true)),
        };

        // Exercise
        wait_for_join(&mut scripted_signaling, Duration::from_millis(20), &shared_remote_support_session);

        // Verify
        assert_eq!(*lock_signals(&signals_to_helper), vec![SignalToHelper::End]);
    }

    #[test]
    fn the_helper_ending_a_remote_support_session_before_joining_leaves_it_ended() {
        // Setup mocks
        let mut scripted_signaling = ScriptedSignaling {
            signals_from_helper: VecDeque::from([Ok(Some(SignalFromHelper::End))]),
            signals_to_helper: Arc::default(),
        };

        // Setup SUT
        let shared_remote_support_session = SharedRemoteSupportSession {
            remote_support_session_state: Arc::new(Mutex::new(RemoteSupportSessionState::Connecting)),
            microphone_on: Arc::new(AtomicBool::new(true)),
            microphone_available: Arc::new(AtomicBool::new(true)),
        };

        // Exercise
        wait_for_join(&mut scripted_signaling, Duration::from_secs(60), &shared_remote_support_session);

        // Verify
        assert_eq!(
            *lock(&shared_remote_support_session.remote_support_session_state),
            RemoteSupportSessionState::Ended
        );
    }

    #[test]
    fn the_helper_ending_a_remote_support_session_before_joining_is_sent_nothing_back() {
        // Setup mocks
        let signals_to_helper = Arc::new(Mutex::new(Vec::new()));
        let mut scripted_signaling = ScriptedSignaling {
            signals_from_helper: VecDeque::from([Ok(Some(SignalFromHelper::End))]),
            signals_to_helper: Arc::clone(&signals_to_helper),
        };

        // Setup SUT
        let shared_remote_support_session = SharedRemoteSupportSession {
            remote_support_session_state: Arc::new(Mutex::new(RemoteSupportSessionState::Connecting)),
            microphone_on: Arc::new(AtomicBool::new(true)),
            microphone_available: Arc::new(AtomicBool::new(true)),
        };

        // Exercise
        wait_for_join(&mut scripted_signaling, Duration::from_secs(60), &shared_remote_support_session);

        // Verify
        assert_eq!(*lock_signals(&signals_to_helper), Vec::new());
    }

    #[test]
    fn a_signaling_failure_before_joining_leaves_the_remote_support_session_not_connected() {
        // Setup mocks
        let mut scripted_signaling = ScriptedSignaling {
            signals_from_helper: VecDeque::from([Err("the relay server is gone".to_string())]),
            signals_to_helper: Arc::default(),
        };

        // Setup SUT
        let shared_remote_support_session = SharedRemoteSupportSession {
            remote_support_session_state: Arc::new(Mutex::new(RemoteSupportSessionState::Connecting)),
            microphone_on: Arc::new(AtomicBool::new(true)),
            microphone_available: Arc::new(AtomicBool::new(true)),
        };

        // Exercise
        wait_for_join(&mut scripted_signaling, Duration::from_secs(60), &shared_remote_support_session);

        // Verify
        assert_eq!(
            *lock(&shared_remote_support_session.remote_support_session_state),
            RemoteSupportSessionState::NotConnected
        );
    }

    #[test]
    fn a_signaling_failure_before_joining_tells_the_helper_nothing() {
        // Setup mocks
        let signals_to_helper = Arc::new(Mutex::new(Vec::new()));
        let mut scripted_signaling = ScriptedSignaling {
            signals_from_helper: VecDeque::from([Err("the relay server is gone".to_string())]),
            signals_to_helper: Arc::clone(&signals_to_helper),
        };

        // Setup SUT
        let shared_remote_support_session = SharedRemoteSupportSession {
            remote_support_session_state: Arc::new(Mutex::new(RemoteSupportSessionState::Connecting)),
            microphone_on: Arc::new(AtomicBool::new(true)),
            microphone_available: Arc::new(AtomicBool::new(true)),
        };

        // Exercise
        wait_for_join(&mut scripted_signaling, Duration::from_secs(60), &shared_remote_support_session);

        // Verify
        assert_eq!(*lock_signals(&signals_to_helper), Vec::new());
    }

    #[test]
    fn the_user_ending_a_remote_support_session_before_the_helper_joins_tells_the_helper() {
        // Setup mocks
        let signals_to_helper = Arc::new(Mutex::new(Vec::new()));
        let mut scripted_signaling = ScriptedSignaling {
            signals_from_helper: VecDeque::new(),
            signals_to_helper: Arc::clone(&signals_to_helper),
        };

        // Setup SUT
        let shared_remote_support_session = SharedRemoteSupportSession {
            remote_support_session_state: Arc::new(Mutex::new(RemoteSupportSessionState::Connecting)),
            microphone_on: Arc::new(AtomicBool::new(true)),
            microphone_available: Arc::new(AtomicBool::new(true)),
        };

        // Exercise
        lock(&shared_remote_support_session.remote_support_session_state).ended();
        wait_for_join(&mut scripted_signaling, Duration::from_secs(60), &shared_remote_support_session);

        // Verify
        assert_eq!(*lock_signals(&signals_to_helper), vec![SignalToHelper::End]);
    }
}
