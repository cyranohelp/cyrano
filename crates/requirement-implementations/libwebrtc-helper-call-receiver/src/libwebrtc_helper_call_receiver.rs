use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use cyrano_ai_support_session::{HelperCall, HelperCallReceiver};

use crate::libwebrtc_helper_call::LibwebrtcHelperCall;
use crate::room::arrived_helper_call::ArrivedHelperCall;
use crate::room::helper_rooms::HelperRooms;
use crate::{PairedHelpers, ScreenVideoSource};

/// How long a helper call that came may wait for the AI support session to
/// take it: the support app gives up after 10 seconds without `ringing`, and
/// says that the computer does not respond. The AI support session may take
/// none for minutes, as while the screen-cast dialog waits under Wayland,
/// and would then ring a helper call that nobody makes any more.
const HELPER_CALL_WAIT_LIMIT: Duration = Duration::from_secs(10);

/// Receives the paired helpers' helper calls, and opens the remote support
/// session that answers one, in the room of their support key on the relay
/// server at `relay_url`, as `docs/support-protocol.md` specifies, showing
/// the screen from `screen_video_source`. It stays in every paired helper's
/// room from its first helper call taken until it is dropped.
pub struct LibwebrtcHelperCallReceiver {
    paired_helpers: Arc<dyn PairedHelpers>,
    helper_rooms: Arc<HelperRooms>,
    arrived_helper_calls: Mutex<Receiver<ArrivedHelperCall>>,
    screen_video_source: ScreenVideoSource,
}

impl LibwebrtcHelperCallReceiver {
    pub fn new(
        paired_helpers: Arc<dyn PairedHelpers>,
        relay_url: String,
        screen_video_source: ScreenVideoSource,
    ) -> LibwebrtcHelperCallReceiver {
        // Before any screenshot of the screen capturer, whose screen casts
        // in this process call PipeWire through libwebrtc's stubs too.
        #[cfg(target_os = "linux")]
        crate::screen_video::load_libwebrtcs_pipewire::load_libwebrtcs_pipewire();
        let (helper_calls, arrived_helper_calls) = channel();
        LibwebrtcHelperCallReceiver {
            helper_rooms: Arc::new(HelperRooms::new(Arc::clone(&paired_helpers), relay_url, helper_calls)),
            paired_helpers,
            arrived_helper_calls: Mutex::new(arrived_helper_calls),
            screen_video_source,
        }
    }
}

impl HelperCallReceiver for LibwebrtcHelperCallReceiver {
    /// Joins the paired helpers' rooms at its first call, which the AI
    /// support session makes once it runs. A helper call that waited longer
    /// than `HELPER_CALL_WAIT_LIMIT`, or whose helper is no longer paired, is
    /// dropped.
    fn next_helper_call(&self) -> Option<Box<dyn HelperCall>> {
        self.helper_rooms.keep();
        let arrived_helper_calls = self.arrived_helper_calls.lock().unwrap_or_else(PoisonError::into_inner);
        for arrived_helper_call in arrived_helper_calls.try_iter() {
            if arrived_helper_call.arrived_at.elapsed() > HELPER_CALL_WAIT_LIMIT {
                continue;
            }
            let Some(helper) =
                self.paired_helpers.helpers().into_iter().find(|helper| helper.id == arrived_helper_call.helper_id)
            else {
                continue;
            };
            let Ok(helper_room) = self.helper_rooms.room(&helper.id) else {
                continue;
            };
            return Some(Box::new(LibwebrtcHelperCall {
                helper,
                helper_call_id: arrived_helper_call.helper_call_id,
                hung_up: arrived_helper_call.hung_up,
                helper_room,
                paired_helpers: Arc::clone(&self.paired_helpers),
                screen_video_source: self.screen_video_source.clone(),
            }));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicBool;
    use std::time::{Instant, SystemTime};

    use cyrano_ai_support_session::Helper;
    use cyrano_support_protocol::{HelperCallId, SupportKey};

    use super::*;
    use crate::UserProfile;

    /// The one paired helper of `helper_id`, with a new support key each time.
    struct OnePairedHelper {
        helper_id: String,
    }

    impl PairedHelpers for OnePairedHelper {
        fn helpers(&self) -> Vec<Helper> {
            vec![Helper { id: self.helper_id.clone(), name: "Andrea".to_string(), photo: None }]
        }

        fn helpers_changed_at(&self) -> Option<SystemTime> {
            None
        }

        fn support_key(&self, _helper_id: &str) -> Result<SupportKey, String> {
            Ok(SupportKey::generate())
        }

        fn user_profile(&self) -> Result<UserProfile, String> {
            Err("not asked".to_string())
        }
    }

    #[test]
    fn a_helper_call_that_waited_longer_than_the_support_app_does_is_dropped() {
        // Setup SUT
        let paired_helpers: Arc<dyn PairedHelpers> = Arc::new(OnePairedHelper { helper_id: "andrea-id".to_string() });
        let (helper_calls, arrived_helper_calls) = channel();
        let helper_call_receiver = LibwebrtcHelperCallReceiver {
            // A relay server that cannot be reached: the room is not needed.
            helper_rooms: Arc::new(HelperRooms::new(
                Arc::clone(&paired_helpers),
                "ws://127.0.0.1:9".to_string(),
                helper_calls.clone(),
            )),
            paired_helpers,
            arrived_helper_calls: Mutex::new(arrived_helper_calls),
            screen_video_source: ScreenVideoSource::LibwebrtcCapturer,
        };

        // Exercise
        helper_calls
            .send(ArrivedHelperCall {
                helper_id: "andrea-id".to_string(),
                helper_call_id: HelperCallId::generate(),
                arrived_at: Instant::now().checked_sub(Duration::from_secs(11)).unwrap(),
                hung_up: Arc::new(AtomicBool::new(false)),
            })
            .unwrap();
        let helper_call = helper_call_receiver.next_helper_call();

        // Verify
        assert!(helper_call.is_none());
    }
}
