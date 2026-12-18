use std::collections::HashMap;
use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime};

use cyrano_support_protocol::RoomKeys;

use crate::PairedHelpers;
use crate::room::arrived_helper_call::ArrivedHelperCall;
use crate::room::helper_room::HelperRoom;

/// How often the rooms check whether the paired helpers changed, which the
/// settings window may do while the desktop app runs, and follow them when
/// they did: a new helper's room is joined, a removed helper's left. A
/// helper who calls right after pairing, while the settings window is still
/// open, finds their room joined.
const HELPERS_CHECK_INTERVAL: Duration = Duration::from_secs(1);
/// How long after a room that could not be joined the rooms try again,
/// though the helpers did not change: the keychain may have been locked.
const JOIN_RETRY_INTERVAL: Duration = Duration::from_secs(30);

/// The rooms of every paired helper, one each, which a thread of their own
/// keeps from when [`HelperRooms::keep`] is first called until they are
/// dropped.
pub(crate) struct HelperRooms {
    paired_helpers: Arc<dyn PairedHelpers>,
    relay_url: String,
    rooms: Arc<Mutex<HashMap<String, HelperRoom>>>,
    helper_calls: Sender<ArrivedHelperCall>,
    keeper: Mutex<Option<RoomKeeper>>,
}

/// The thread that keeps the rooms, which ends when `stop` is dropped.
struct RoomKeeper {
    stop: Option<Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl HelperRooms {
    /// The rooms of `paired_helpers` on the relay server at `relay_url`,
    /// which pass their fresh helper calls to `helper_calls`.
    pub(crate) fn new(
        paired_helpers: Arc<dyn PairedHelpers>,
        relay_url: String,
        helper_calls: Sender<ArrivedHelperCall>,
    ) -> HelperRooms {
        HelperRooms { paired_helpers, relay_url, rooms: Arc::default(), helper_calls, keeper: Mutex::new(None) }
    }

    /// Starts keeping the rooms, once: joining them now, and following the
    /// helpers after. Not before, so that a desktop app made from a new
    /// configuration, which waits to take over, receives no helper call
    /// meanwhile.
    pub(crate) fn keep(&self) {
        let mut keeper = self.keeper.lock().unwrap_or_else(PoisonError::into_inner);
        if keeper.is_some() {
            return;
        }
        let (stop, stop_receiver) = channel::<()>();
        let rooms_of_helpers = self.rooms_of_helpers();
        let spawned = thread::Builder::new().name("helper-rooms".to_string()).spawn(move || {
            let mut last_following = None;
            loop {
                rooms_of_helpers.follow_helpers_if_due(&mut last_following);
                match stop_receiver.recv_timeout(HELPERS_CHECK_INTERVAL) {
                    Err(RecvTimeoutError::Timeout) => {}
                    Ok(()) | Err(RecvTimeoutError::Disconnected) => return,
                }
            }
        });
        match spawned {
            Ok(thread) => *keeper = Some(RoomKeeper { stop: Some(stop), thread: Some(thread) }),
            Err(error) => eprintln!("cyrano: the helpers' rooms cannot be kept: {error}"),
        }
    }

    /// The room of the helper of `helper_id`, joined now if it is not yet.
    /// It may read the keychain, which may wait.
    pub(crate) fn room(&self, helper_id: &str) -> Result<HelperRoom, String> {
        self.rooms_of_helpers().room(helper_id)
    }

    fn rooms_of_helpers(&self) -> RoomsOfHelpers {
        RoomsOfHelpers {
            paired_helpers: Arc::clone(&self.paired_helpers),
            relay_url: self.relay_url.clone(),
            rooms: Arc::clone(&self.rooms),
            helper_calls: self.helper_calls.clone(),
        }
    }
}

impl Drop for RoomKeeper {
    fn drop(&mut self) {
        drop(self.stop.take());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// When the keeper's thread last followed the helpers.
struct HelpersFollowing {
    /// When the helpers had last changed then.
    helpers_changed_at: Option<SystemTime>,
    /// When a room could not be joined then, if one could not.
    failed_at: Option<Instant>,
}

/// What joining and leaving the rooms needs, which the keeper's thread
/// holds.
struct RoomsOfHelpers {
    paired_helpers: Arc<dyn PairedHelpers>,
    relay_url: String,
    rooms: Arc<Mutex<HashMap<String, HelperRoom>>>,
    helper_calls: Sender<ArrivedHelperCall>,
}

impl RoomsOfHelpers {
    /// Follows the helpers the first time, then when they changed since
    /// `last_following`, or when a room could not be joined then and it is
    /// time to try again, and records this following in its place.
    fn follow_helpers_if_due(&self, last_following: &mut Option<HelpersFollowing>) {
        // Read before the helpers: a change while they are read is followed
        // at the next check.
        let helpers_changed_at = self.paired_helpers.helpers_changed_at();
        let due = last_following.as_ref().is_none_or(|last_following| {
            last_following.helpers_changed_at != helpers_changed_at
                || last_following.failed_at.is_some_and(|failed_at| failed_at.elapsed() >= JOIN_RETRY_INTERVAL)
        });
        if due {
            let all_joined = self.follow_helpers();
            *last_following =
                Some(HelpersFollowing { helpers_changed_at, failed_at: (!all_joined).then(Instant::now) });
        }
    }

    /// Joins the room of each paired helper who has none, and leaves the
    /// rooms of the helpers who are no longer paired: whether every room
    /// could be joined.
    fn follow_helpers(&self) -> bool {
        let helper_ids: Vec<String> = self.paired_helpers.helpers().into_iter().map(|helper| helper.id).collect();
        // Dropped outside the lock: leaving waits for the room's thread.
        let left_rooms: Vec<HelperRoom> = {
            let mut rooms = lock(&self.rooms);
            let left_helper_ids: Vec<String> =
                rooms.keys().filter(|helper_id| !helper_ids.contains(helper_id)).cloned().collect();
            left_helper_ids.iter().filter_map(|helper_id| rooms.remove(helper_id)).collect()
        };
        drop(left_rooms);
        let mut all_joined = true;
        for helper_id in &helper_ids {
            if let Err(error) = self.room(helper_id) {
                eprintln!("cyrano: a helper's room cannot be joined: {error}");
                all_joined = false;
            }
        }
        all_joined
    }

    fn room(&self, helper_id: &str) -> Result<HelperRoom, String> {
        if let Some(helper_room) = lock(&self.rooms).get(helper_id) {
            return Ok(helper_room.clone());
        }
        let support_key = self.paired_helpers.support_key(helper_id)?;
        let mut rooms = lock(&self.rooms);
        // Another thread may have joined it while the key was read.
        if let Some(helper_room) = rooms.get(helper_id) {
            return Ok(helper_room.clone());
        }
        let helper_room = HelperRoom::start(
            helper_id.to_string(),
            self.relay_url.clone(),
            RoomKeys::derive(&support_key),
            self.helper_calls.clone(),
        )?;
        rooms.insert(helper_id.to_string(), helper_room.clone());
        Ok(helper_room)
    }
}

fn lock(rooms: &Mutex<HashMap<String, HelperRoom>>) -> MutexGuard<'_, HashMap<String, HelperRoom>> {
    rooms.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Against a local relay server in the test's process, on a free port, with
/// a relay client in the support app's place.
#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::UNIX_EPOCH;

    use cyrano_ai_support_session::Helper;
    use cyrano_relay_client::RelayClient;
    use cyrano_relay_server::LocalRelayServer;
    use cyrano_support_protocol::{HelperCallId, Role, RoomContent, RoomMessage, SupportKey};

    use super::*;
    use crate::UserProfile;

    /// Paired helpers that the test changes as the settings window would,
    /// which count how often they are read.
    #[derive(Default)]
    struct ChangingPairedHelpers {
        helpers_and_support_keys: Mutex<Vec<(Helper, [u8; 32])>>,
        helpers_changed_at: Mutex<Option<SystemTime>>,
        helpers_reads: AtomicUsize,
    }

    impl ChangingPairedHelpers {
        fn pair(&self, helper: Helper, support_key: &SupportKey, changed_at: SystemTime) {
            self.helpers_and_support_keys.lock().unwrap().push((helper, *support_key.as_bytes()));
            *self.helpers_changed_at.lock().unwrap() = Some(changed_at);
        }
    }

    impl PairedHelpers for ChangingPairedHelpers {
        fn helpers(&self) -> Vec<Helper> {
            self.helpers_reads.fetch_add(1, Ordering::Relaxed);
            self.helpers_and_support_keys.lock().unwrap().iter().map(|(helper, _)| helper.clone()).collect()
        }

        fn helpers_changed_at(&self) -> Option<SystemTime> {
            *self.helpers_changed_at.lock().unwrap()
        }

        fn support_key(&self, helper_id: &str) -> Result<SupportKey, String> {
            let helpers_and_support_keys = self.helpers_and_support_keys.lock().unwrap();
            let (_, support_key_bytes) =
                helpers_and_support_keys.iter().find(|(helper, _)| helper.id == helper_id).ok_or("not paired")?;
            Ok(SupportKey::from_bytes(*support_key_bytes))
        }

        fn user_profile(&self) -> Result<UserProfile, String> {
            Err("not asked".to_string())
        }
    }

    fn now_milliseconds() -> u64 {
        u64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap()
    }

    #[test]
    fn a_helper_paired_while_the_rooms_are_kept_can_call_within_seconds() {
        // Setup SUT
        let local_relay_server = LocalRelayServer::start("127.0.0.1:0".parse().unwrap()).unwrap();
        let changing_paired_helpers = Arc::new(ChangingPairedHelpers::default());
        let (helper_calls, arrived_helper_calls) = channel();
        let helper_rooms = HelperRooms::new(
            Arc::clone(&changing_paired_helpers) as Arc<dyn PairedHelpers>,
            local_relay_server.url().to_string(),
            helper_calls,
        );
        helper_rooms.keep();
        // The first following, before the helper is paired.
        while changing_paired_helpers.helpers_reads.load(Ordering::Relaxed) == 0 {
            thread::sleep(Duration::from_millis(10));
        }
        let support_key = SupportKey::generate();
        let support_app = RelayClient::connect(local_relay_server.url()).unwrap();
        support_app.join_room(RoomKeys::derive(&support_key).join_token()).unwrap();

        // Exercise
        changing_paired_helpers.pair(
            Helper { id: "andrea-id".to_string(), name: "Andrea".to_string(), photo: None },
            &support_key,
            UNIX_EPOCH + Duration::from_secs(1),
        );
        // Well within the 10 seconds that the support app waits for an
        // answer; a call sent before the room is joined is lost.
        let deadline = Instant::now() + Duration::from_secs(3);
        let mut arrived_helper_call = None;
        while arrived_helper_call.is_none() && Instant::now() < deadline {
            let call = RoomContent::Call { helper_call_id: HelperCallId::generate(), sent_at: now_milliseconds() };
            support_app.send(RoomMessage::seal(&RoomKeys::derive(&support_key), Role::SupportApp, &call)).unwrap();
            arrived_helper_call = arrived_helper_calls.recv_timeout(Duration::from_millis(200)).ok();
        }

        // Verify
        assert_eq!(
            arrived_helper_call.map(|arrived_helper_call| arrived_helper_call.helper_id),
            Some("andrea-id".to_string())
        );
    }

    #[test]
    fn the_helpers_are_not_read_again_while_they_do_not_change() {
        // Setup SUT
        let changing_paired_helpers = Arc::new(ChangingPairedHelpers::default());
        let (helper_calls, _arrived_helper_calls) = channel();
        let helper_rooms = HelperRooms::new(
            Arc::clone(&changing_paired_helpers) as Arc<dyn PairedHelpers>,
            "ws://127.0.0.1:9".to_string(),
            helper_calls,
        );

        // Exercise
        helper_rooms.keep();
        // Longer than two checks.
        thread::sleep(HELPERS_CHECK_INTERVAL * 5 / 2);

        // Verify
        assert_eq!(changing_paired_helpers.helpers_reads.load(Ordering::Relaxed), 1);
    }
}
