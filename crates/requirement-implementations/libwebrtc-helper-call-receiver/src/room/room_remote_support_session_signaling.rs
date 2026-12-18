use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use cyrano_support_protocol::{HelperCallId, RemoteSupportSessionId, RoomContent};

use crate::room::room_link::RoomLink;
use crate::{RemoteSupportSessionSignaling, SignalFromHelper, SignalToHelper, UserProfile};

/// How often the `open` is sent until the support app's `ready` comes: the
/// relay server keeps no message, so an `open` that reached it while the
/// support app that called was between connections is lost, as is one that
/// did not leave while the desktop app's was.
const OPEN_REPEAT_INTERVAL: Duration = Duration::from_secs(1);

/// The signaling of one remote support session, which answers a helper call,
/// with the support app that made it, as `docs/support-protocol.md`
/// specifies it: room messages in the room of their support key. It sends its
/// `open` every `OPEN_REPEAT_INTERVAL` until the support app's `ready` comes.
/// It passes on the support app's `ready`, its answer and the end of the
/// remote support session, and the helper's hang-up of the helper call
/// before the `ready` as its end, and ignores every other message: of other
/// remote support sessions, and the helper calls'.
pub(crate) struct RoomRemoteSupportSessionSignaling {
    room_link: RoomLink,
    remote_support_session_id: RemoteSupportSessionId,
    /// What the `open` shows the helper.
    user_profile: UserProfile,
    /// The helper call that the remote support session answers, which the
    /// `open` names.
    helper_call_id: HelperCallId,
    /// Whether the helper hung up that helper call, which the room sets when
    /// their `hangUp` comes: one that crossed the user's answer, after which
    /// the support app that called ignores the `open`, and sends no `ready`.
    hung_up: Arc<AtomicBool>,
    /// When the `open` is due next, until the support app is ready.
    open_due_at: Option<Instant>,
    /// Whether the support app has said that it is ready.
    joined: bool,
}

impl RoomRemoteSupportSessionSignaling {
    /// The signaling of the remote support session `remote_support_session_id`, in the
    /// room of `room_link`, from the user of `user_profile`, answering the
    /// helper call of `helper_call_id`, which `hung_up` says the helper hung
    /// up.
    pub(crate) fn new(
        room_link: RoomLink,
        remote_support_session_id: RemoteSupportSessionId,
        user_profile: UserProfile,
        helper_call_id: HelperCallId,
        hung_up: Arc<AtomicBool>,
    ) -> RoomRemoteSupportSessionSignaling {
        RoomRemoteSupportSessionSignaling {
            room_link,
            remote_support_session_id,
            user_profile,
            helper_call_id,
            hung_up,
            open_due_at: Some(Instant::now()),
            joined: false,
        }
    }

    /// Sends the `open` whenever it is due, until the support app is ready.
    fn send_open_when_due(&mut self) {
        let Some(open_due_at) = self.open_due_at else {
            return;
        };
        if Instant::now() < open_due_at {
            return;
        }
        let open = RoomContent::Open {
            remote_support_session_id: self.remote_support_session_id,
            helper_call_id: self.helper_call_id,
            user_name: self.user_profile.name.clone(),
            user_photo: self.user_profile.photo.clone(),
        };
        if let Err(error) = self.room_link.send(&open) {
            eprintln!("cyrano: the remote support session's open did not leave: {error}");
        }
        self.open_due_at = Some(Instant::now() + OPEN_REPEAT_INTERVAL);
    }

    /// The signal that a support app's `room_content` gives the remote support
    /// session, if any.
    fn signal_of(&mut self, room_content: RoomContent) -> Option<SignalFromHelper> {
        match room_content {
            RoomContent::Ready { remote_support_session_id }
                if remote_support_session_id == self.remote_support_session_id =>
            {
                self.joined = true;
                self.open_due_at = None;
                Some(SignalFromHelper::Ready)
            }
            RoomContent::Answer { remote_support_session_id, sdp }
                if remote_support_session_id == self.remote_support_session_id && self.joined =>
            {
                Some(SignalFromHelper::Answer { sdp })
            }
            RoomContent::End { remote_support_session_id }
                if remote_support_session_id == self.remote_support_session_id =>
            {
                Some(SignalFromHelper::End)
            }
            // Another remote support session's; `open` and `offer` are the
            // desktop app's own.
            RoomContent::Ready { .. }
            | RoomContent::Answer { .. }
            | RoomContent::End { .. }
            | RoomContent::Open { .. }
            | RoomContent::Offer { .. }
            // Helper calls are not a remote support session's.
            | RoomContent::Call { .. }
            | RoomContent::HangUp { .. }
            | RoomContent::Ringing { .. }
            | RoomContent::Busy { .. }
            | RoomContent::Declined { .. }
            | RoomContent::NotAnswered { .. } => None,
        }
    }
}

impl RemoteSupportSessionSignaling for RoomRemoteSupportSessionSignaling {
    fn send(&mut self, signal: SignalToHelper) -> Result<(), String> {
        let room_content = match signal {
            SignalToHelper::Offer { sdp } => {
                RoomContent::Offer { remote_support_session_id: self.remote_support_session_id, sdp }
            }
            SignalToHelper::End => RoomContent::End { remote_support_session_id: self.remote_support_session_id },
        };
        self.room_link.send(&room_content)
    }

    /// Handles at most one room message: None also when it gives the remote support
    /// session no signal, as the remote support session asks again at once.
    fn receive(&mut self, timeout: Duration) -> Result<Option<SignalFromHelper>, String> {
        // Once the support app is ready, it has the helper call, and no
        // longer hangs it up.
        if !self.joined && self.hung_up.load(Ordering::Relaxed) {
            return Ok(Some(SignalFromHelper::End));
        }
        self.send_open_when_due();
        let room_content = self.room_link.receive(timeout)?;
        Ok(room_content.and_then(|room_content| self.signal_of(room_content)))
    }
}

/// Against a local relay server in the test's process, on a free port, with
/// a relay client in the support app's place.
#[cfg(test)]
mod tests {
    use std::net::TcpListener;
    use std::time::{SystemTime, UNIX_EPOCH};

    use cyrano_relay_client::{PassedMessage, RelayClient};
    use cyrano_relay_server::LocalRelayServer;
    use cyrano_support_protocol::{Role, RoomKeys, RoomMessage, SupportKey, UserName, UserPhoto};

    use super::*;
    use crate::room::helper_room::HelperRoom;

    /// How long a test waits for a message that should come.
    const MESSAGE_TIMEOUT: Duration = Duration::from_secs(5);
    /// How long a test waits before it concludes that a message will not
    /// come.
    const SILENCE: Duration = Duration::from_millis(500);

    fn start_local_relay_server() -> LocalRelayServer {
        LocalRelayServer::start("127.0.0.1:0".parse().unwrap()).unwrap()
    }

    /// A support app in the room of `support_key`.
    fn join_as_support_app(local_relay_server: &LocalRelayServer, support_key: &SupportKey) -> RelayClient {
        let relay_client = RelayClient::connect(local_relay_server.url()).unwrap();
        relay_client.join_room(RoomKeys::derive(support_key).join_token()).unwrap();
        relay_client
    }

    fn send_as_support_app(relay_client: &RelayClient, support_key: &SupportKey, room_content: &RoomContent) {
        let room_message = RoomMessage::seal(&RoomKeys::derive(support_key), Role::SupportApp, room_content);
        relay_client.send(room_message).unwrap();
    }

    /// The next content but `open` that the support app receives.
    fn next_content_but_open(relay_client: &RelayClient, support_key: &SupportKey) -> Option<RoomContent> {
        loop {
            let Some(PassedMessage::RoomMessage(room_message)) = relay_client.receive(MESSAGE_TIMEOUT).unwrap() else {
                return None;
            };
            match room_message.open(&RoomKeys::derive(support_key), Role::SupportApp).unwrap() {
                RoomContent::Open { .. } => {}
                room_content @ (RoomContent::Ready { .. }
                | RoomContent::Offer { .. }
                | RoomContent::Answer { .. }
                | RoomContent::End { .. }
                | RoomContent::Call { .. }
                | RoomContent::HangUp { .. }
                | RoomContent::Ringing { .. }
                | RoomContent::Busy { .. }
                | RoomContent::Declined { .. }
                | RoomContent::NotAnswered { .. }) => return Some(room_content),
            }
        }
    }

    /// The signal of the first room message that passes, ignoring the
    /// receptions that pass none, within `MESSAGE_TIMEOUT`.
    fn receive_signal(signaling: &mut RoomRemoteSupportSessionSignaling) -> Option<SignalFromHelper> {
        let deadline = Instant::now() + MESSAGE_TIMEOUT;
        while Instant::now() < deadline {
            if let Some(signal) = signaling.receive(SILENCE).unwrap() {
                return Some(signal);
            }
        }
        None
    }

    /// The desktop app's room of `support_key`, once it has joined it.
    fn joined_helper_room(local_relay_server: &LocalRelayServer, support_key: &SupportKey) -> HelperRoom {
        let (helper_calls, _) = std::sync::mpsc::channel();
        let helper_room = HelperRoom::start(
            "andrea-id".to_string(),
            local_relay_server.url().to_string(),
            RoomKeys::derive(support_key),
            helper_calls,
        )
        .unwrap();
        let deadline = Instant::now() + MESSAGE_TIMEOUT;
        while !helper_room.connected() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
        helper_room
    }

    fn desktop_app_signaling(
        local_relay_server: &LocalRelayServer,
        support_key: &SupportKey,
        remote_support_session_id: RemoteSupportSessionId,
        user_profile: UserProfile,
        helper_call_id: HelperCallId,
    ) -> RoomRemoteSupportSessionSignaling {
        let helper_room = joined_helper_room(local_relay_server, support_key);
        RoomRemoteSupportSessionSignaling::new(
            helper_room.link(),
            remote_support_session_id,
            user_profile,
            helper_call_id,
            Arc::new(AtomicBool::new(false)),
        )
    }

    #[test]
    fn the_open_names_the_helper_call_that_it_answers() {
        // Setup SUT
        let local_relay_server = start_local_relay_server();
        let support_key = SupportKey::generate();
        let support_app = join_as_support_app(&local_relay_server, &support_key);
        let remote_support_session_id = RemoteSupportSessionId::generate();
        let helper_call_id = HelperCallId::generate();
        let mut signaling = desktop_app_signaling(
            &local_relay_server,
            &support_key,
            remote_support_session_id,
            UserProfile { name: UserName::parse("Goda").unwrap(), photo: None },
            helper_call_id,
        );

        // Exercise
        signaling.receive(SILENCE).unwrap();
        let passed_message = support_app.receive(MESSAGE_TIMEOUT).unwrap();

        // Verify
        let Some(PassedMessage::RoomMessage(room_message)) = passed_message else {
            panic!("no room message: {passed_message:?}");
        };
        assert_eq!(
            room_message.open(&RoomKeys::derive(&support_key), Role::SupportApp),
            Ok(RoomContent::Open {
                remote_support_session_id,
                helper_call_id,
                user_name: UserName::parse("Goda").unwrap(),
                user_photo: None
            })
        );
    }

    #[test]
    fn an_open_that_did_not_leave_is_sent_again_once_the_connection_is_back() {
        // Setup SUT
        let unused_address = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
        let support_key = SupportKey::generate();
        let (helper_calls, _) = std::sync::mpsc::channel();
        let helper_room = HelperRoom::start(
            "andrea-id".to_string(),
            format!("ws://{unused_address}"),
            RoomKeys::derive(&support_key),
            helper_calls,
        )
        .unwrap();
        // The first attempt to join fails at once.
        std::thread::sleep(SILENCE);
        let remote_support_session_id = RemoteSupportSessionId::generate();
        let mut signaling = RoomRemoteSupportSessionSignaling::new(
            helper_room.link(),
            remote_support_session_id,
            UserProfile { name: UserName::parse("Goda").unwrap(), photo: None },
            HelperCallId::generate(),
            Arc::new(AtomicBool::new(false)),
        );
        // The link's attempt to join fails too, and the open with it.
        signaling.receive(SILENCE).unwrap();
        let local_relay_server = LocalRelayServer::start(unused_address).unwrap();
        let support_app = join_as_support_app(&local_relay_server, &support_key);

        // Exercise
        // The room joins again within seconds.
        let deadline = Instant::now() + Duration::from_secs(8);
        let mut passed_message = None;
        while passed_message.is_none() && Instant::now() < deadline {
            signaling.receive(Duration::from_millis(100)).unwrap();
            passed_message = support_app.receive(Duration::from_millis(100)).unwrap();
        }

        // Verify
        let Some(PassedMessage::RoomMessage(room_message)) = passed_message else {
            panic!("no room message: {passed_message:?}");
        };
        assert!(matches!(
            room_message.open(&RoomKeys::derive(&support_key), Role::SupportApp),
            Ok(RoomContent::Open { remote_support_session_id: opened_id, .. }) if opened_id == remote_support_session_id
        ));
    }

    #[test]
    fn the_open_carries_the_users_photo_of_the_largest_length() {
        // Setup SUT
        let local_relay_server = start_local_relay_server();
        let support_key = SupportKey::generate();
        let support_app = join_as_support_app(&local_relay_server, &support_key);
        let mut jpeg = vec![0xFF, 0xD8];
        jpeg.resize(UserPhoto::MAXIMUM_LENGTH, 0x5A);
        let user_photo = UserPhoto::parse(jpeg).unwrap();
        let mut signaling = desktop_app_signaling(
            &local_relay_server,
            &support_key,
            RemoteSupportSessionId::generate(),
            UserProfile { name: UserName::parse("Goda").unwrap(), photo: Some(user_photo.clone()) },
            HelperCallId::generate(),
        );

        // Exercise
        signaling.receive(SILENCE).unwrap();
        let passed_message = support_app.receive(MESSAGE_TIMEOUT).unwrap();

        // Verify
        let Some(PassedMessage::RoomMessage(room_message)) = passed_message else {
            panic!("no room message: {passed_message:?}");
        };
        let room_content = room_message.open(&RoomKeys::derive(&support_key), Role::SupportApp).unwrap();
        let RoomContent::Open { user_photo: sent_user_photo, .. } = room_content else {
            panic!("not an open: {room_content:?}");
        };
        assert_eq!(sent_user_photo, Some(user_photo));
    }

    #[test]
    fn the_support_apps_ready_is_passed_on() {
        // Setup SUT
        let local_relay_server = start_local_relay_server();
        let support_key = SupportKey::generate();
        let support_app = join_as_support_app(&local_relay_server, &support_key);
        let remote_support_session_id = RemoteSupportSessionId::generate();
        let mut signaling = desktop_app_signaling(
            &local_relay_server,
            &support_key,
            remote_support_session_id,
            UserProfile { name: UserName::parse("Goda").unwrap(), photo: None },
            HelperCallId::generate(),
        );

        // Exercise
        let ready = RoomContent::Ready { remote_support_session_id };
        send_as_support_app(&support_app, &support_key, &ready);
        let signal = receive_signal(&mut signaling);

        // Verify
        assert_eq!(signal, Some(SignalFromHelper::Ready));
    }

    #[test]
    fn the_offer_goes_to_the_support_app_once_it_is_ready() {
        // Setup SUT
        let local_relay_server = start_local_relay_server();
        let support_key = SupportKey::generate();
        let support_app = join_as_support_app(&local_relay_server, &support_key);
        let remote_support_session_id = RemoteSupportSessionId::generate();
        let mut signaling = desktop_app_signaling(
            &local_relay_server,
            &support_key,
            remote_support_session_id,
            UserProfile { name: UserName::parse("Goda").unwrap(), photo: None },
            HelperCallId::generate(),
        );
        send_as_support_app(&support_app, &support_key, &RoomContent::Ready { remote_support_session_id });
        receive_signal(&mut signaling);

        // Exercise
        signaling.send(SignalToHelper::Offer { sdp: "v=0 offer".to_string() }).unwrap();
        let room_content = next_content_but_open(&support_app, &support_key);

        // Verify
        assert_eq!(room_content, Some(RoomContent::Offer { remote_support_session_id, sdp: "v=0 offer".to_string() }));
    }

    #[test]
    fn the_open_is_sent_again_until_the_support_app_is_ready() {
        // Setup SUT
        let local_relay_server = start_local_relay_server();
        let support_key = SupportKey::generate();
        let support_app = join_as_support_app(&local_relay_server, &support_key);
        let remote_support_session_id = RemoteSupportSessionId::generate();
        let mut signaling = desktop_app_signaling(
            &local_relay_server,
            &support_key,
            remote_support_session_id,
            UserProfile { name: UserName::parse("Goda").unwrap(), photo: None },
            HelperCallId::generate(),
        );
        signaling.receive(SILENCE).unwrap();
        support_app.receive(MESSAGE_TIMEOUT).unwrap();

        // Exercise
        // Longer than the open waits to be sent again.
        for _ in 0..3 {
            signaling.receive(SILENCE).unwrap();
        }
        let passed_message = support_app.receive(SILENCE).unwrap();

        // Verify
        let Some(PassedMessage::RoomMessage(room_message)) = passed_message else {
            panic!("no room message: {passed_message:?}");
        };
        assert!(matches!(
            room_message.open(&RoomKeys::derive(&support_key), Role::SupportApp),
            Ok(RoomContent::Open { remote_support_session_id: opened_id, .. }) if opened_id == remote_support_session_id
        ));
    }

    #[test]
    fn the_open_is_not_sent_again_once_the_support_app_is_ready() {
        // Setup SUT
        let local_relay_server = start_local_relay_server();
        let support_key = SupportKey::generate();
        let support_app = join_as_support_app(&local_relay_server, &support_key);
        let remote_support_session_id = RemoteSupportSessionId::generate();
        let mut signaling = desktop_app_signaling(
            &local_relay_server,
            &support_key,
            remote_support_session_id,
            UserProfile { name: UserName::parse("Goda").unwrap(), photo: None },
            HelperCallId::generate(),
        );
        send_as_support_app(&support_app, &support_key, &RoomContent::Ready { remote_support_session_id });
        receive_signal(&mut signaling);
        // The opens sent before the ready came.
        while support_app.receive(SILENCE).unwrap().is_some() {}

        // Exercise
        // Longer than an open waits to be sent again.
        for _ in 0..3 {
            signaling.receive(SILENCE).unwrap();
        }
        let passed_message = support_app.receive(SILENCE).unwrap();

        // Verify
        assert!(passed_message.is_none(), "{passed_message:?}");
    }

    #[test]
    fn the_helpers_hang_up_of_the_answered_helper_call_ends_the_remote_support_session() {
        // Setup SUT
        let local_relay_server = start_local_relay_server();
        let support_key = SupportKey::generate();
        let support_app = join_as_support_app(&local_relay_server, &support_key);
        let (helper_calls, arrived_helper_calls) = std::sync::mpsc::channel();
        let helper_room = HelperRoom::start(
            "andrea-id".to_string(),
            local_relay_server.url().to_string(),
            RoomKeys::derive(&support_key),
            helper_calls,
        )
        .unwrap();
        let helper_call_id = HelperCallId::generate();
        let sent_at = u64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
        let mut arrived_helper_call = None;
        // A call sent before the room is joined is lost.
        let deadline = Instant::now() + MESSAGE_TIMEOUT;
        while arrived_helper_call.is_none() && Instant::now() < deadline {
            send_as_support_app(&support_app, &support_key, &RoomContent::Call { helper_call_id, sent_at });
            arrived_helper_call = arrived_helper_calls.recv_timeout(Duration::from_millis(100)).ok();
        }
        let mut signaling = RoomRemoteSupportSessionSignaling::new(
            helper_room.link(),
            RemoteSupportSessionId::generate(),
            UserProfile { name: UserName::parse("Goda").unwrap(), photo: None },
            helper_call_id,
            arrived_helper_call.unwrap().hung_up,
        );

        // Exercise
        send_as_support_app(&support_app, &support_key, &RoomContent::HangUp { helper_call_id });
        let signal = receive_signal(&mut signaling);

        // Verify
        assert_eq!(signal, Some(SignalFromHelper::End));
    }

    #[test]
    fn a_ready_for_another_remote_support_session_is_ignored() {
        // Setup SUT
        let local_relay_server = start_local_relay_server();
        let support_key = SupportKey::generate();
        let support_app = join_as_support_app(&local_relay_server, &support_key);
        let remote_support_session_id = RemoteSupportSessionId::generate();
        let mut signaling = desktop_app_signaling(
            &local_relay_server,
            &support_key,
            remote_support_session_id,
            UserProfile { name: UserName::parse("Goda").unwrap(), photo: None },
            HelperCallId::generate(),
        );

        // Exercise
        let ready = RoomContent::Ready { remote_support_session_id: RemoteSupportSessionId::generate() };
        send_as_support_app(&support_app, &support_key, &ready);
        // An end that passes, after it: the first signal shows whether the
        // ready passed too.
        send_as_support_app(&support_app, &support_key, &RoomContent::End { remote_support_session_id });
        let signal = receive_signal(&mut signaling);

        // Verify
        assert_eq!(signal, Some(SignalFromHelper::End));
    }

    #[test]
    fn a_message_sealed_with_another_support_key_is_ignored() {
        // Setup SUT
        let local_relay_server = start_local_relay_server();
        let support_key = SupportKey::generate();
        let support_app = join_as_support_app(&local_relay_server, &support_key);
        let remote_support_session_id = RemoteSupportSessionId::generate();
        let mut signaling = desktop_app_signaling(
            &local_relay_server,
            &support_key,
            remote_support_session_id,
            UserProfile { name: UserName::parse("Goda").unwrap(), photo: None },
            HelperCallId::generate(),
        );

        // Exercise
        let ready = RoomContent::Ready { remote_support_session_id };
        send_as_support_app(&support_app, &SupportKey::generate(), &ready);
        // An end that passes, after it: the first signal shows whether the
        // ready passed too.
        send_as_support_app(&support_app, &support_key, &RoomContent::End { remote_support_session_id });
        let signal = receive_signal(&mut signaling);

        // Verify
        assert_eq!(signal, Some(SignalFromHelper::End));
    }

    #[test]
    fn the_answer_of_the_support_app_that_was_ready_is_passed_on() {
        // Setup SUT
        let local_relay_server = start_local_relay_server();
        let support_key = SupportKey::generate();
        let support_app = join_as_support_app(&local_relay_server, &support_key);
        let remote_support_session_id = RemoteSupportSessionId::generate();
        let mut signaling = desktop_app_signaling(
            &local_relay_server,
            &support_key,
            remote_support_session_id,
            UserProfile { name: UserName::parse("Goda").unwrap(), photo: None },
            HelperCallId::generate(),
        );
        let ready = RoomContent::Ready { remote_support_session_id };
        send_as_support_app(&support_app, &support_key, &ready);
        receive_signal(&mut signaling);
        signaling.send(SignalToHelper::Offer { sdp: "v=0 offer".to_string() }).unwrap();

        // Exercise
        let answer = RoomContent::Answer { remote_support_session_id, sdp: "v=0 answer".to_string() };
        send_as_support_app(&support_app, &support_key, &answer);
        let signal = receive_signal(&mut signaling);

        // Verify
        assert_eq!(signal, Some(SignalFromHelper::Answer { sdp: "v=0 answer".to_string() }));
    }

    #[test]
    fn the_support_apps_end_is_passed_on() {
        // Setup SUT
        let local_relay_server = start_local_relay_server();
        let support_key = SupportKey::generate();
        let support_app = join_as_support_app(&local_relay_server, &support_key);
        let remote_support_session_id = RemoteSupportSessionId::generate();
        let mut signaling = desktop_app_signaling(
            &local_relay_server,
            &support_key,
            remote_support_session_id,
            UserProfile { name: UserName::parse("Goda").unwrap(), photo: None },
            HelperCallId::generate(),
        );

        // Exercise
        send_as_support_app(&support_app, &support_key, &RoomContent::End { remote_support_session_id });
        let signal = receive_signal(&mut signaling);

        // Verify
        assert_eq!(signal, Some(SignalFromHelper::End));
    }

    #[test]
    fn ending_sends_the_end_to_the_support_app() {
        // Setup SUT
        let local_relay_server = start_local_relay_server();
        let support_key = SupportKey::generate();
        let support_app = join_as_support_app(&local_relay_server, &support_key);
        let remote_support_session_id = RemoteSupportSessionId::generate();
        let mut signaling = desktop_app_signaling(
            &local_relay_server,
            &support_key,
            remote_support_session_id,
            UserProfile { name: UserName::parse("Goda").unwrap(), photo: None },
            HelperCallId::generate(),
        );

        // Exercise
        signaling.send(SignalToHelper::End).unwrap();
        let room_content = next_content_but_open(&support_app, &support_key);

        // Verify
        assert_eq!(room_content, Some(RoomContent::End { remote_support_session_id }));
    }
}
