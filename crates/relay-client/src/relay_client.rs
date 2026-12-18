use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use cyrano_support_protocol::{ClientMessage, RequestId, ServerMessage};
use cyrano_websocket::{WebSocketUrl, connect_websocket};

use crate::keep_alive::KeepAlive;
use crate::run_relay_worker::run_relay_worker;
use crate::worker_command::WorkerCommand;
use crate::{PassedMessage, RelayFailure};

/// How long a read of the socket waits before its thread sends what the
/// client asked meanwhile.
const POLL_INTERVAL: Duration = Duration::from_millis(20);
/// The longest wait for each answer.
const ANSWER_TIMEOUT: Duration = Duration::from_secs(15);

/// A connection to a relay server. It blocks: each request waits for its
/// answer. A thread of its own owns the socket, and keeps the messages that
/// the server passes until [`RelayClient::receive`] takes them. Dropping it closes the connection.
///
/// It pings the server every few minutes, and at once after the computer
/// slept, and closes when no pong comes: a socket that went half-open, as
/// one can during sleep or a change of network, would otherwise stay open
/// and receive nothing.
///
/// A connection is in a room only from its `joinRoom` to its end: once it
/// has closed, which [`RelayClient::receive`] reports, a new one must
/// connect and join the room again with the same join token.
pub struct RelayClient {
    commands: Sender<WorkerCommand>,
    passed_messages: Receiver<PassedMessage>,
    next_request_id: AtomicU64,
    worker: Option<JoinHandle<()>>,
}

impl RelayClient {
    /// Connects to the relay server at `url`, its WebSocket URL: `wss://`,
    /// or `ws://` for one on this computer.
    pub fn connect(url: &str) -> Result<Self, RelayFailure> {
        Self::connect_keeping_alive(url, KeepAlive::RELAY_SERVER)
    }

    /// Connects to the relay server at `url`, pinging it as `keep_alive`
    /// says.
    pub(crate) fn connect_keeping_alive(url: &str, keep_alive: KeepAlive) -> Result<Self, RelayFailure> {
        let websocket_url = WebSocketUrl::try_from(url).map_err(RelayFailure::Connection)?;
        let socket = connect_websocket(&websocket_url, None, POLL_INTERVAL)
            .map_err(|connect_failure| RelayFailure::Connection(connect_failure.to_string()))?;
        let (commands, command_receiver) = channel();
        let (passed_message_sender, passed_messages) = channel();
        let worker = thread::Builder::new()
            .name("relay-client".to_owned())
            .spawn(move || run_relay_worker(socket, command_receiver, passed_message_sender, keep_alive))
            .map_err(|error| RelayFailure::Connection(format!("cannot start its thread: {error}")))?;
        Ok(Self { commands, passed_messages, next_request_id: AtomicU64::new(1), worker: Some(worker) })
    }

    /// Sends the request that `client_message_of` makes with a new request
    /// ID, and waits for its answer. `error`, `rateLimited` and `tooLarge`
    /// fail.
    pub(crate) fn request(
        &self,
        client_message_of: impl FnOnce(RequestId) -> ClientMessage,
    ) -> Result<ServerMessage, RelayFailure> {
        let request_id = RequestId(self.next_request_id.fetch_add(1, Ordering::Relaxed));
        let (answer, answer_receiver) = channel();
        let command = WorkerCommand::Request { client_message: client_message_of(request_id), answer };
        self.commands.send(command).map_err(|_| closed())?;
        match answer_receiver.recv_timeout(ANSWER_TIMEOUT) {
            Ok(server_message) => answer_result(server_message),
            Err(RecvTimeoutError::Timeout) => {
                Err(RelayFailure::Connection(format!("no answer within {} seconds", ANSWER_TIMEOUT.as_secs())))
            }
            Err(RecvTimeoutError::Disconnected) => Err(closed()),
        }
    }

    /// The next message that the server passed, waiting for one at most
    /// `timeout`: `None` if none came. It fails once the connection has
    /// closed and every message is taken.
    pub fn receive(&self, timeout: Duration) -> Result<Option<PassedMessage>, RelayFailure> {
        match self.passed_messages.recv_timeout(timeout) {
            Ok(passed_message) => Ok(Some(passed_message)),
            Err(RecvTimeoutError::Timeout) => Ok(None),
            Err(RecvTimeoutError::Disconnected) => Err(closed()),
        }
    }
}

impl Drop for RelayClient {
    fn drop(&mut self) {
        // A worker that has ended needs no telling.
        let _ = self.commands.send(WorkerCommand::Close);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

/// An answer, or the failure that it says.
fn answer_result(server_message: ServerMessage) -> Result<ServerMessage, RelayFailure> {
    match server_message {
        ServerMessage::Error { code, message, .. } => Err(RelayFailure::Refused { code, message }),
        ServerMessage::RateLimited { .. } => Err(RelayFailure::RateLimited),
        ServerMessage::TooLarge { .. } => Err(RelayFailure::TooLarge),
        answer @ (ServerMessage::RoomJoined { .. }
        | ServerMessage::RoomFull { .. }
        | ServerMessage::Sent { .. }
        | ServerMessage::NameplateOpened { .. }
        | ServerMessage::NoNameplate { .. }
        | ServerMessage::NameplateJoined { .. }
        | ServerMessage::UnknownNameplate { .. }
        | ServerMessage::NameplateSent { .. }
        | ServerMessage::NameplateClosed { .. }
        | ServerMessage::Message { .. }
        | ServerMessage::NameplatePayload { .. }) => Ok(answer),
    }
}

pub(crate) fn closed() -> RelayFailure {
    RelayFailure::Connection("the connection has closed".to_owned())
}

/// Against a local relay server in the test's process, on a free port.
#[cfg(test)]
mod tests {
    use std::net::TcpListener;

    use cyrano_relay_server::LocalRelayServer;
    use cyrano_support_protocol::{JoinToken, RoomMessage};

    use super::*;

    fn start_local_relay_server() -> LocalRelayServer {
        LocalRelayServer::start("127.0.0.1:0".parse().unwrap()).unwrap()
    }

    #[test]
    fn a_connection_whose_server_does_not_answer_its_ping_closes() {
        // Setup SUT
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("ws://{}", listener.local_addr().unwrap());
        // A server that accepts the connection and then never reads it, as
        // one that a half-open socket no longer reaches.
        let silent_server = thread::spawn(move || tungstenite::accept(listener.accept().unwrap().0).unwrap());
        let keep_alive =
            KeepAlive { ping_interval: Duration::from_millis(100), pong_timeout: Duration::from_millis(300) };
        let relay_client = RelayClient::connect_keeping_alive(&url, keep_alive).unwrap();
        let _silent_server_socket = silent_server.join().unwrap();

        // Exercise
        let received = relay_client.receive(Duration::from_secs(5));

        // Verify
        assert!(matches!(received, Err(RelayFailure::Connection(_))));
    }

    #[test]
    fn a_connection_whose_server_answers_its_pings_stays_open() {
        // Setup SUT
        let local_relay_server = start_local_relay_server();
        let keep_alive =
            KeepAlive { ping_interval: Duration::from_millis(50), pong_timeout: Duration::from_millis(300) };
        let relay_client = RelayClient::connect_keeping_alive(local_relay_server.url(), keep_alive).unwrap();

        // Exercise
        let received = relay_client.receive(Duration::from_secs(1));

        // Verify
        assert!(matches!(received, Ok(None)));
    }

    #[test]
    fn connecting_where_no_server_listens_fails() {
        // Exercise
        let relay_client = RelayClient::connect("ws://127.0.0.1:9");

        // Verify
        assert!(matches!(relay_client, Err(RelayFailure::Connection(_))));
    }

    #[test]
    fn a_room_message_reaches_another_connection_of_the_room() {
        // Setup SUT
        let local_relay_server = start_local_relay_server();
        let join_token = JoinToken::from_bytes([1; 32]);
        let desktop_app_client = RelayClient::connect(local_relay_server.url()).unwrap();
        let support_app_client = RelayClient::connect(local_relay_server.url()).unwrap();
        desktop_app_client.join_room(&join_token).unwrap();
        support_app_client.join_room(&join_token).unwrap();

        // Exercise
        desktop_app_client.send(RoomMessage::from_bytes(vec![1, 2, 3])).unwrap();
        let passed_message = support_app_client.receive(Duration::from_secs(5)).unwrap();

        // Verify
        assert_eq!(passed_message, Some(PassedMessage::RoomMessage(RoomMessage::from_bytes(vec![1, 2, 3]))));
    }

    #[test]
    fn a_room_message_does_not_reach_a_connection_of_another_room() {
        // Setup SUT
        let local_relay_server = start_local_relay_server();
        let desktop_app_client = RelayClient::connect(local_relay_server.url()).unwrap();
        let stranger_client = RelayClient::connect(local_relay_server.url()).unwrap();
        desktop_app_client.join_room(&JoinToken::from_bytes([1; 32])).unwrap();
        stranger_client.join_room(&JoinToken::from_bytes([2; 32])).unwrap();

        // Exercise
        desktop_app_client.send(RoomMessage::from_bytes(vec![1, 2, 3])).unwrap();
        let passed_message = stranger_client.receive(Duration::from_millis(500)).unwrap();

        // Verify
        assert_eq!(passed_message, None);
    }

    #[test]
    fn a_new_connection_that_joins_the_room_again_receives_its_messages() {
        // Setup SUT
        let local_relay_server = start_local_relay_server();
        let join_token = JoinToken::from_bytes([1; 32]);
        let desktop_app_client = RelayClient::connect(local_relay_server.url()).unwrap();
        desktop_app_client.join_room(&join_token).unwrap();
        let first_support_app_client = RelayClient::connect(local_relay_server.url()).unwrap();
        first_support_app_client.join_room(&join_token).unwrap();
        drop(first_support_app_client);

        // Exercise
        let second_support_app_client = RelayClient::connect(local_relay_server.url()).unwrap();
        second_support_app_client.join_room(&join_token).unwrap();
        desktop_app_client.send(RoomMessage::from_bytes(vec![4])).unwrap();
        let passed_message = second_support_app_client.receive(Duration::from_secs(5)).unwrap();

        // Verify
        assert_eq!(passed_message, Some(PassedMessage::RoomMessage(RoomMessage::from_bytes(vec![4]))));
    }
}
