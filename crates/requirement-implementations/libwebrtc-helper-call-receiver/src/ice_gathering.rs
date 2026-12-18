use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use cyrano_ai_support_session::RemoteSupportSessionState;
use libwebrtc::prelude::{IceGatheringState, PeerConnection};

use crate::remote_support_session_state_changes::RemoteSupportSessionStateChanges;
use crate::run_remote_support_session::lock;
use crate::sdp_with_candidates::GatheredCandidate;

/// How long ICE may take to gather its candidates. A STUN server that does
/// not answer only loses its own candidates.
const GATHERING_TIMEOUT: Duration = Duration::from_secs(10);

/// How often the end of gathering is checked.
const GATHERING_POLL_INTERVAL: Duration = Duration::from_millis(20);

/// The ICE candidates that a peer connection gathers for its offer.
pub(crate) struct IceGathering {
    gathered_candidates: Arc<Mutex<Vec<GatheredCandidate>>>,
    gathering_complete: Arc<AtomicBool>,
}

impl IceGathering {
    /// Collects the candidates of `peer_connection` from now on.
    pub(crate) fn watch(peer_connection: &PeerConnection) -> Self {
        let gathered_candidates = Arc::new(Mutex::new(Vec::new()));
        let candidates_to_gather = Arc::clone(&gathered_candidates);
        peer_connection.on_ice_candidate(Some(Box::new(move |ice_candidate| {
            candidates_to_gather.lock().unwrap_or_else(PoisonError::into_inner).push(GatheredCandidate {
                // libwebrtc gives each candidate it gathers the index of its
                // section, never the -1 of a candidate without one.
                media_section_index: ice_candidate.sdp_mline_index() as usize,
                candidate: ice_candidate.candidate(),
            });
        })));
        let gathering_complete = Arc::new(AtomicBool::new(false));
        let gathering_completed = Arc::clone(&gathering_complete);
        peer_connection.on_ice_gathering_state_change(Some(Box::new(move |gathering_state| {
            if gathering_state == IceGatheringState::Complete {
                gathering_completed.store(true, Ordering::Relaxed);
            }
        })));
        IceGathering { gathered_candidates, gathering_complete }
    }

    /// Waits until gathering is complete, or has taken too long, and gives
    /// the candidates gathered. None when the remote support session of
    /// `remote_support_session_state` is over meanwhile.
    pub(crate) fn wait(
        &self,
        remote_support_session_state: &Mutex<RemoteSupportSessionState>,
    ) -> Option<Vec<GatheredCandidate>> {
        let gathering_started = Instant::now();
        while !self.gathering_complete.load(Ordering::Relaxed) && gathering_started.elapsed() < GATHERING_TIMEOUT {
            if lock(remote_support_session_state).is_over() {
                return None;
            }
            thread::sleep(GATHERING_POLL_INTERVAL);
        }
        Some(self.gathered_candidates.lock().unwrap_or_else(PoisonError::into_inner).clone())
    }
}
