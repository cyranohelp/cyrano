//! The desktop app's side of helper calls, against a local relay server in
//! the test's process, on a free port, with a relay client in the support
//! app's place: from the call that the helper's support app sends to the
//! answers that it receives, with no remote support session's media.

use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use cyrano_ai_support_session::{Helper, HelperCall, HelperCallReceiver};
use cyrano_libwebrtc_helper_call_receiver::{
    LibwebrtcHelperCallReceiver, PairedHelpers, ScreenVideoSource, UserProfile,
};
use cyrano_relay_client::{PassedMessage, RelayClient};
use cyrano_relay_server::LocalRelayServer;
use cyrano_support_protocol::{HelperCallId, Role, RoomContent, RoomKeys, RoomMessage, SupportKey, UserName};

/// How long a test waits for what should come.
const PATIENCE: Duration = Duration::from_secs(10);

/// One paired helper, whose support key the test holds.
struct OnePairedHelper {
    helper: Helper,
    support_key: SupportKey,
}

impl PairedHelpers for OnePairedHelper {
    fn helpers(&self) -> Vec<Helper> {
        vec![self.helper.clone()]
    }

    fn helpers_changed_at(&self) -> Option<SystemTime> {
        None
    }

    fn support_key(&self, _helper_id: &str) -> Result<SupportKey, String> {
        Ok(SupportKey::from_bytes(*self.support_key.as_bytes()))
    }

    fn user_profile(&self) -> Result<UserProfile, String> {
        Ok(UserProfile { name: UserName::parse("Goda").unwrap(), photo: None })
    }
}

fn now_milliseconds() -> u64 {
    u64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap()
}

/// Sends a new helper call from `support_app`, again and again until the
/// desktop app, which joins its rooms at its first poll, takes one: the
/// helper call taken, if any, and the IDs of every helper call sent.
fn call_until_taken(
    helper_call_receiver: &LibwebrtcHelperCallReceiver,
    support_app: &RelayClient,
    support_key: &SupportKey,
) -> (Option<Box<dyn HelperCall>>, Vec<HelperCallId>) {
    let mut sent_helper_call_ids = Vec::new();
    let deadline = Instant::now() + PATIENCE;
    while Instant::now() < deadline {
        if let Some(helper_call) = helper_call_receiver.next_helper_call() {
            return (Some(helper_call), sent_helper_call_ids);
        }
        let helper_call_id = HelperCallId::generate();
        let call = RoomContent::Call { helper_call_id, sent_at: now_milliseconds() };
        support_app.send(RoomMessage::seal(&RoomKeys::derive(support_key), Role::SupportApp, &call)).unwrap();
        sent_helper_call_ids.push(helper_call_id);
        thread::sleep(Duration::from_millis(200));
    }
    (None, sent_helper_call_ids)
}

/// The next content that `is_wanted` accepts that `support_app` receives,
/// within `PATIENCE`.
fn next_room_content(
    support_app: &RelayClient,
    support_key: &SupportKey,
    is_wanted: impl Fn(&RoomContent) -> bool,
) -> Option<RoomContent> {
    let deadline = Instant::now() + PATIENCE;
    while Instant::now() < deadline {
        if let Some(PassedMessage::RoomMessage(room_message)) = support_app.receive(PATIENCE).unwrap()
            && let Ok(room_content) = room_message.open(&RoomKeys::derive(support_key), Role::SupportApp)
            && is_wanted(&room_content)
        {
            return Some(room_content);
        }
    }
    None
}

#[test]
fn a_call_from_the_helpers_support_app_comes_as_their_helper_call() {
    // Setup SUT
    let local_relay_server = LocalRelayServer::start("127.0.0.1:0".parse().unwrap()).unwrap();
    let support_key = SupportKey::generate();
    let helper_call_receiver = LibwebrtcHelperCallReceiver::new(
        Arc::new(OnePairedHelper {
            helper: Helper { id: "andrea-id".to_string(), name: "Andrea".to_string(), photo: None },
            support_key: SupportKey::from_bytes(*support_key.as_bytes()),
        }),
        local_relay_server.url().to_string(),
        ScreenVideoSource::LibwebrtcCapturer,
    );
    let support_app = RelayClient::connect(local_relay_server.url()).unwrap();
    support_app.join_room(RoomKeys::derive(&support_key).join_token()).unwrap();

    // Exercise
    let (helper_call, _) = call_until_taken(&helper_call_receiver, &support_app, &support_key);

    // Verify
    assert_eq!(
        helper_call.map(|helper_call| helper_call.helper()),
        Some(Helper { id: "andrea-id".to_string(), name: "Andrea".to_string(), photo: None })
    );
}

#[test]
fn ringing_a_helper_call_tells_the_helpers_support_app() {
    // Setup SUT
    let local_relay_server = LocalRelayServer::start("127.0.0.1:0".parse().unwrap()).unwrap();
    let support_key = SupportKey::generate();
    let helper_call_receiver = LibwebrtcHelperCallReceiver::new(
        Arc::new(OnePairedHelper {
            helper: Helper { id: "andrea-id".to_string(), name: "Andrea".to_string(), photo: None },
            support_key: SupportKey::from_bytes(*support_key.as_bytes()),
        }),
        local_relay_server.url().to_string(),
        ScreenVideoSource::LibwebrtcCapturer,
    );
    let support_app = RelayClient::connect(local_relay_server.url()).unwrap();
    support_app.join_room(RoomKeys::derive(&support_key).join_token()).unwrap();
    let (helper_call, sent_helper_call_ids) = call_until_taken(&helper_call_receiver, &support_app, &support_key);
    let helper_call = helper_call.unwrap();

    // Exercise
    helper_call.ring();
    let ringing = next_room_content(&support_app, &support_key, |room_content| {
        matches!(room_content, RoomContent::Ringing { .. })
    });

    // Verify
    let Some(RoomContent::Ringing { helper_call_id }) = ringing else {
        panic!("no ringing: {ringing:?}");
    };
    assert!(sent_helper_call_ids.contains(&helper_call_id));
}

#[test]
fn answering_a_helper_call_opens_a_remote_support_session_that_names_it() {
    // Setup SUT
    let local_relay_server = LocalRelayServer::start("127.0.0.1:0".parse().unwrap()).unwrap();
    let support_key = SupportKey::generate();
    let helper_call_receiver = LibwebrtcHelperCallReceiver::new(
        Arc::new(OnePairedHelper {
            helper: Helper { id: "andrea-id".to_string(), name: "Andrea".to_string(), photo: None },
            support_key: SupportKey::from_bytes(*support_key.as_bytes()),
        }),
        local_relay_server.url().to_string(),
        ScreenVideoSource::LibwebrtcCapturer,
    );
    let support_app = RelayClient::connect(local_relay_server.url()).unwrap();
    support_app.join_room(RoomKeys::derive(&support_key).join_token()).unwrap();
    let (helper_call, sent_helper_call_ids) = call_until_taken(&helper_call_receiver, &support_app, &support_key);
    let helper_call = helper_call.unwrap();

    // Exercise
    let _remote_support_session = helper_call.answer();
    let open =
        next_room_content(&support_app, &support_key, |room_content| matches!(room_content, RoomContent::Open { .. }));

    // Verify
    let Some(RoomContent::Open { helper_call_id, .. }) = open else {
        panic!("no open: {open:?}");
    };
    assert!(sent_helper_call_ids.contains(&helper_call_id));
}
