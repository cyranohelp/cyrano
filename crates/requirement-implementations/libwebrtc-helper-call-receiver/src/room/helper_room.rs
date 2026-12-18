use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use cyrano_support_protocol::{HelperCallId, RoomContent, RoomKeys};

use crate::room::arrived_helper_call::ArrivedHelperCall;
use crate::room::room_connection::RoomConnection;
use crate::room::room_link::RoomLink;
use crate::room::seen_helper_calls::SeenHelperCalls;

/// How long the room's thread waits for a support app's message before it
/// handles what it was asked meanwhile.
const POLL_INTERVAL: Duration = Duration::from_millis(50);
/// A remote support session's link to the room ends once the connection
/// has been lost this long, counted from the link if it was lost before:
/// the remote support session cannot go on.
const LINK_RECONNECTION_TIME: Duration = Duration::from_secs(60);
/// How long the room remembers a helper call, to note its hang-up: longer
/// than it rings.
const HELPER_CALL_MEMORY: Duration = Duration::from_secs(120);

pub(crate) enum HelperRoomCommand {
    /// Sends `room_content`, and says on `sent`, if any, whether it left.
    Send { room_content: RoomContent, sent: Option<Sender<Result<(), String>>> },
    /// Passes the remote support session's signaling that support apps send
    /// to `room_contents`, in place of any link before, and reconnects at
    /// once if the connection is lost.
    Link { room_contents: Sender<RoomContent> },
}

/// The desktop app in the room of one helper's support key, for as long as
/// it runs: one connection to the relay server per helper, which joins the
/// room again whenever it closes, on a thread of its own. It receives the
/// helper calls, and carries the signaling of the remote support
/// session with them, through its link. Its thread leaves the room once
/// every clone of it and every link is dropped.
#[derive(Clone)]
pub(crate) struct HelperRoom {
    shared: Arc<HelperRoomThread>,
}

struct HelperRoomThread {
    commands: Sender<HelperRoomCommand>,
    /// Whether the room's connection is joined now, which the tests wait for.
    #[cfg(test)]
    connected: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl HelperRoom {
    /// Joins the room of `room_keys` through the relay server at
    /// `relay_url`, for the helper of `helper_id`, whose fresh helper
    /// calls it passes to `helper_calls`.
    pub(crate) fn start(
        helper_id: String,
        relay_url: String,
        room_keys: RoomKeys,
        helper_calls: Sender<ArrivedHelperCall>,
    ) -> Result<HelperRoom, String> {
        let (commands, command_receiver) = channel();
        let connected = Arc::new(AtomicBool::new(false));
        let thread_connected = Arc::clone(&connected);
        let thread = thread::Builder::new()
            .name("helper-room".to_string())
            .spawn(move || {
                let room_connection = RoomConnection::connect(&relay_url, room_keys);
                RoomThread {
                    helper_id,
                    room_connection,
                    helper_calls,
                    seen_helper_calls: SeenHelperCalls::default(),
                    remembered_helper_calls: Vec::new(),
                    link: None,
                    linked_at: Instant::now(),
                }
                .run(&command_receiver, &thread_connected);
            })
            .map_err(|error| format!("cannot start the room's thread: {error}"))?;
        Ok(HelperRoom {
            shared: Arc::new(HelperRoomThread {
                commands,
                #[cfg(test)]
                connected,
                thread: Some(thread),
            }),
        })
    }

    /// Sends `room_content` to the helper's support apps, without waiting.
    pub(crate) fn send(&self, room_content: RoomContent) {
        self.command(HelperRoomCommand::Send { room_content, sent: None });
    }

    /// A new link for a remote support session's signaling, which ends any
    /// link before.
    pub(crate) fn link(&self) -> RoomLink {
        let (room_contents, room_content_receiver) = channel();
        self.command(HelperRoomCommand::Link { room_contents });
        RoomLink::new(self.clone(), room_content_receiver)
    }

    #[cfg(test)]
    pub(crate) fn connected(&self) -> bool {
        self.shared.connected.load(Ordering::Relaxed)
    }

    pub(crate) fn command(&self, helper_room_command: HelperRoomCommand) {
        // The thread ends only once every clone of the room is dropped.
        let _ = self.shared.commands.send(helper_room_command);
    }
}

impl Drop for HelperRoomThread {
    fn drop(&mut self) {
        // Dropping `commands` ends the thread at its next poll.
        let (commands, _) = channel();
        drop(std::mem::replace(&mut self.commands, commands));
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// What the room's thread holds.
struct RoomThread {
    helper_id: String,
    room_connection: RoomConnection,
    helper_calls: Sender<ArrivedHelperCall>,
    seen_helper_calls: SeenHelperCalls,
    /// The helper calls that came lately, with when, whose hang-ups the
    /// room notes.
    remembered_helper_calls: Vec<(HelperCallId, Instant, Arc<AtomicBool>)>,
    link: Option<Sender<RoomContent>>,
    /// When the link was made.
    linked_at: Instant,
}

impl RoomThread {
    fn run(mut self, commands: &Receiver<HelperRoomCommand>, connected: &AtomicBool) {
        while self.handle_commands(commands) {
            let lost_at = self.room_connection.lost_at();
            connected.store(lost_at.is_none(), Ordering::Relaxed);
            if lost_at.is_some_and(|lost_at| lost_at.max(self.linked_at).elapsed() >= LINK_RECONNECTION_TIME) {
                self.link = None;
            }
            if let Some(room_content) = self.room_connection.receive(POLL_INTERVAL) {
                // A link made while the message came is its recipient.
                if !self.handle_commands(commands) {
                    return;
                }
                self.receive(room_content);
            }
        }
    }

    /// Handles every command that came: false once the room is dropped.
    fn handle_commands(&mut self, commands: &Receiver<HelperRoomCommand>) -> bool {
        loop {
            match commands.try_recv() {
                Ok(helper_room_command) => self.handle(helper_room_command),
                Err(TryRecvError::Empty) => return true,
                Err(TryRecvError::Disconnected) => return false,
            }
        }
    }

    fn handle(&mut self, helper_room_command: HelperRoomCommand) {
        match helper_room_command {
            HelperRoomCommand::Send { room_content, sent } => {
                let result = self.room_connection.send(&room_content);
                match sent {
                    // The link may have given up waiting.
                    Some(sent) => drop(sent.send(result)),
                    None => {
                        if let Err(error) = result {
                            eprintln!("cyrano: a room message did not leave: {error}");
                        }
                    }
                }
            }
            HelperRoomCommand::Link { room_contents } => {
                // The connection may have been lost long ago, and wait long
                // to try again: the remote support session needs it now.
                self.room_connection.reconnect_now();
                self.link = Some(room_contents);
                self.linked_at = Instant::now();
            }
        }
    }

    /// Passes on what a support app sent: a helper call that is fresh and
    /// new, the hang-up of one that came, and a remote support session's
    /// signaling to the link.
    fn receive(&mut self, room_content: RoomContent) {
        match room_content {
            RoomContent::Call { helper_call_id, sent_at } => self.receive_helper_call(helper_call_id, sent_at),
            RoomContent::HangUp { helper_call_id } => {
                for (remembered_helper_call_id, _, hung_up) in &self.remembered_helper_calls {
                    if *remembered_helper_call_id == helper_call_id {
                        hung_up.store(true, Ordering::Relaxed);
                    }
                }
            }
            room_content @ (RoomContent::Ready { .. } | RoomContent::Answer { .. } | RoomContent::End { .. }) => {
                if let Some(link) = &self.link
                    && link.send(room_content).is_err()
                {
                    self.link = None;
                }
            }
            // The desktop app's own, which a support app's role cannot seal.
            RoomContent::Open { .. }
            | RoomContent::Offer { .. }
            | RoomContent::Ringing { .. }
            | RoomContent::Busy { .. }
            | RoomContent::Declined { .. }
            | RoomContent::NotAnswered { .. } => {}
        }
    }

    fn receive_helper_call(&mut self, helper_call_id: HelperCallId, sent_at: u64) {
        // A clock before the Unix epoch makes every helper call stale.
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since_epoch| since_epoch.as_millis());
        let now = u64::try_from(now).unwrap_or(u64::MAX);
        if !self.seen_helper_calls.admit(helper_call_id, sent_at, now) {
            eprintln!("cyrano: a helper call that is stale, or came before, is ignored");
            return;
        }
        self.remembered_helper_calls.retain(|(_, came_at, _)| came_at.elapsed() < HELPER_CALL_MEMORY);
        let hung_up = Arc::new(AtomicBool::new(false));
        self.remembered_helper_calls.push((helper_call_id, Instant::now(), Arc::clone(&hung_up)));
        // The helper call receiver is gone only as the desktop app quits.
        let _ = self.helper_calls.send(ArrivedHelperCall {
            helper_id: self.helper_id.clone(),
            helper_call_id,
            arrived_at: Instant::now(),
            hung_up,
        });
    }
}

/// Against a local relay server in the test's process, on a free port, with
/// a relay client in the support app's place.
#[cfg(test)]
mod tests {
    use std::net::TcpListener;
    use std::sync::mpsc::RecvTimeoutError;

    use cyrano_relay_client::{PassedMessage, RelayClient};
    use cyrano_relay_server::LocalRelayServer;
    use cyrano_support_protocol::{Role, RoomMessage, SupportKey};

    use super::*;

    /// How long a test waits for what should come.
    const PATIENCE: Duration = Duration::from_secs(5);
    /// How long a test waits before it concludes that nothing will come.
    const SILENCE: Duration = Duration::from_millis(500);

    /// The desktop app's room of `support_key`, whose helper calls go to
    /// `helper_calls`, once it has joined it.
    fn joined_helper_room(
        local_relay_server: &LocalRelayServer,
        support_key: &SupportKey,
        helper_calls: Sender<ArrivedHelperCall>,
    ) -> HelperRoom {
        let helper_room = HelperRoom::start(
            "andrea-id".to_string(),
            local_relay_server.url().to_string(),
            RoomKeys::derive(support_key),
            helper_calls,
        )
        .unwrap();
        let deadline = Instant::now() + PATIENCE;
        while !helper_room.connected() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(10));
        }
        helper_room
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

    fn now_milliseconds() -> u64 {
        u64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap()
    }

    #[test]
    fn a_fresh_call_comes_as_a_helper_call_of_the_rooms_helper() {
        // Setup SUT
        let local_relay_server = LocalRelayServer::start("127.0.0.1:0".parse().unwrap()).unwrap();
        let support_key = SupportKey::generate();
        let (helper_calls, arrived_helper_calls) = channel();
        let _helper_room = joined_helper_room(&local_relay_server, &support_key, helper_calls);
        let support_app = join_as_support_app(&local_relay_server, &support_key);

        // Exercise
        let helper_call_id = HelperCallId::generate();
        send_as_support_app(
            &support_app,
            &support_key,
            &RoomContent::Call { helper_call_id, sent_at: now_milliseconds() },
        );
        let arrived_helper_call = arrived_helper_calls.recv_timeout(PATIENCE).unwrap();

        // Verify
        assert_eq!(
            (arrived_helper_call.helper_id, arrived_helper_call.helper_call_id),
            ("andrea-id".to_string(), helper_call_id)
        );
    }

    #[test]
    fn a_helper_call_that_comes_again_is_ignored() {
        // Setup SUT
        let local_relay_server = LocalRelayServer::start("127.0.0.1:0".parse().unwrap()).unwrap();
        let support_key = SupportKey::generate();
        let (helper_calls, arrived_helper_calls) = channel();
        let _helper_room = joined_helper_room(&local_relay_server, &support_key, helper_calls);
        let support_app = join_as_support_app(&local_relay_server, &support_key);
        let call = RoomContent::Call { helper_call_id: HelperCallId::generate(), sent_at: now_milliseconds() };
        send_as_support_app(&support_app, &support_key, &call);
        arrived_helper_calls.recv_timeout(PATIENCE).unwrap();

        // Exercise
        send_as_support_app(&support_app, &support_key, &call);
        let arrived_again = arrived_helper_calls.recv_timeout(SILENCE);

        // Verify
        assert!(matches!(arrived_again, Err(RecvTimeoutError::Timeout)));
    }

    #[test]
    fn a_helper_call_sent_long_ago_is_ignored() {
        // Setup SUT
        let local_relay_server = LocalRelayServer::start("127.0.0.1:0".parse().unwrap()).unwrap();
        let support_key = SupportKey::generate();
        let (helper_calls, arrived_helper_calls) = channel();
        let _helper_room = joined_helper_room(&local_relay_server, &support_key, helper_calls);
        let support_app = join_as_support_app(&local_relay_server, &support_key);

        // Exercise
        send_as_support_app(
            &support_app,
            &support_key,
            &RoomContent::Call { helper_call_id: HelperCallId::generate(), sent_at: now_milliseconds() - 600_000 },
        );
        let arrived = arrived_helper_calls.recv_timeout(SILENCE);

        // Verify
        assert!(matches!(arrived, Err(RecvTimeoutError::Timeout)));
    }

    #[test]
    fn the_helpers_hang_up_marks_their_helper_call_hung_up() {
        // Setup SUT
        let local_relay_server = LocalRelayServer::start("127.0.0.1:0".parse().unwrap()).unwrap();
        let support_key = SupportKey::generate();
        let (helper_calls, arrived_helper_calls) = channel();
        let _helper_room = joined_helper_room(&local_relay_server, &support_key, helper_calls);
        let support_app = join_as_support_app(&local_relay_server, &support_key);
        let helper_call_id = HelperCallId::generate();
        send_as_support_app(
            &support_app,
            &support_key,
            &RoomContent::Call { helper_call_id, sent_at: now_milliseconds() },
        );
        let arrived_helper_call = arrived_helper_calls.recv_timeout(PATIENCE).unwrap();

        // Exercise
        send_as_support_app(&support_app, &support_key, &RoomContent::HangUp { helper_call_id });
        let deadline = Instant::now() + PATIENCE;
        while !arrived_helper_call.hung_up.load(Ordering::Relaxed) && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(10));
        }

        // Verify
        assert!(arrived_helper_call.hung_up.load(Ordering::Relaxed));
    }

    #[test]
    fn a_link_made_while_the_connection_is_lost_reconnects_at_once() {
        // Setup SUT
        let unused_address = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
        let support_key = SupportKey::generate();
        let (helper_calls, _arrived_helper_calls) = channel();
        let helper_room = HelperRoom::start(
            "andrea-id".to_string(),
            format!("ws://{unused_address}"),
            RoomKeys::derive(&support_key),
            helper_calls,
        )
        .unwrap();
        // The first attempt fails at once, and the next waits seconds.
        thread::sleep(SILENCE);
        let _local_relay_server = LocalRelayServer::start(unused_address).unwrap();

        // Exercise
        let _room_link = helper_room.link();
        let deadline = Instant::now() + Duration::from_secs(2);
        while !helper_room.connected() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(10));
        }

        // Verify
        assert!(helper_room.connected());
    }

    #[test]
    fn dropping_a_room_whose_relay_server_does_not_answer_does_not_wait_for_it() {
        // Setup SUT
        // A listener that never accepts: the WebSocket handshake waits for
        // an answer that does not come.
        let silent_listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let (helper_calls, _arrived_helper_calls) = channel();
        let helper_room = HelperRoom::start(
            "andrea-id".to_string(),
            format!("ws://{}", silent_listener.local_addr().unwrap()),
            RoomKeys::derive(&SupportKey::generate()),
            helper_calls,
        )
        .unwrap();
        thread::sleep(Duration::from_millis(100));

        // Exercise
        let dropping_started_at = Instant::now();
        drop(helper_room);
        let dropping_time = dropping_started_at.elapsed();

        // Verify
        assert!(dropping_time < Duration::from_secs(1), "dropping took {dropping_time:?}");
    }

    #[test]
    fn what_the_room_sends_reaches_the_support_app() {
        // Setup SUT
        let local_relay_server = LocalRelayServer::start("127.0.0.1:0".parse().unwrap()).unwrap();
        let support_key = SupportKey::generate();
        let (helper_calls, _arrived_helper_calls) = channel();
        let helper_room = joined_helper_room(&local_relay_server, &support_key, helper_calls);
        let support_app = join_as_support_app(&local_relay_server, &support_key);
        let helper_call_id = HelperCallId::generate();

        // Exercise
        helper_room.send(RoomContent::Ringing { helper_call_id });
        let passed_message = support_app.receive(PATIENCE).unwrap();

        // Verify
        let Some(PassedMessage::RoomMessage(room_message)) = passed_message else {
            panic!("no room message: {passed_message:?}");
        };
        assert_eq!(
            room_message.open(&RoomKeys::derive(&support_key), Role::SupportApp),
            Ok(RoomContent::Ringing { helper_call_id })
        );
    }
}
