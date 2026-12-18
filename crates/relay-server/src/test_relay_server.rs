//! A relay server in memory for the tests, which records what it delivers:
//! messages in, messages out.

use std::collections::{HashSet, VecDeque};
use std::sync::Mutex;

use cyrano_support_protocol::{ClientMessage, JoinToken, Nameplate, RequestId, ServerMessage};
use pollster::block_on;

use crate::storage::in_memory_relay_storage::InMemoryRelayStorage;
use crate::{ConnectionId, RelayDelivery, RelayServer};

/// Records every message, and delivers to every connection but those gone.
#[derive(Default)]
pub(crate) struct RecordingDelivery {
    deliveries: Mutex<Vec<(String, ServerMessage)>>,
    gone_connections: Mutex<HashSet<String>>,
}

impl RelayDelivery for RecordingDelivery {
    async fn deliver(&self, connection_id: &ConnectionId, message: &ServerMessage) -> bool {
        if self.gone_connections.lock().unwrap().contains(&connection_id.0) {
            return false;
        }
        self.deliveries.lock().unwrap().push((connection_id.0.clone(), message.clone()));
        true
    }
}

pub(crate) struct TestRelayServer {
    server: RelayServer<InMemoryRelayStorage, RecordingDelivery>,
}

impl TestRelayServer {
    /// A server that draws nameplates at random.
    pub(crate) fn new() -> Self {
        Self { server: RelayServer::new(InMemoryRelayStorage::default(), RecordingDelivery::default()) }
    }

    /// A server that draws the nameplates `draws`, in order, and fails the
    /// test if it draws more.
    pub(crate) fn with_nameplate_draws(draws: impl IntoIterator<Item = u16>) -> Self {
        let draws: Mutex<VecDeque<Nameplate>> =
            Mutex::new(draws.into_iter().map(|draw| Nameplate::new(draw).unwrap()).collect());
        let draw_nameplate = move || draws.lock().unwrap().pop_front().expect("the server drew more nameplates");
        let server = RelayServer {
            storage: InMemoryRelayStorage::default(),
            delivery: RecordingDelivery::default(),
            draw_nameplate: Box::new(draw_nameplate),
        };
        Self { server }
    }

    /// Opens the connection `connection`.
    pub(crate) fn connect(&self, connection: &str, now: u64) {
        block_on(self.server.connect(&ConnectionId(connection.to_owned()), now)).unwrap();
    }

    /// Opens the connection `connection` and joins the room of `join_token`.
    pub(crate) fn connect_to_room(&self, connection: &str, join_token: &JoinToken, now: u64) {
        self.connect(connection, now);
        let join_room = ClientMessage::JoinRoom { request_id: RequestId(0), join_token: join_token.clone() };
        let deliveries = self.request(connection, &join_room, now);
        assert!(matches!(deliveries[..], [(_, ServerMessage::RoomJoined { .. })]), "{deliveries:?}");
    }

    /// Sends a request on `connection`, and gives what the server delivered
    /// meanwhile, to which connection.
    pub(crate) fn request(
        &self,
        connection: &str,
        client_message: &ClientMessage,
        now: u64,
    ) -> Vec<(String, ServerMessage)> {
        self.receive_text(connection, &serde_json::to_string(client_message).unwrap(), now)
    }

    /// Sends a text message on `connection`, and gives what the server
    /// delivered meanwhile.
    pub(crate) fn receive_text(&self, connection: &str, text: &str, now: u64) -> Vec<(String, ServerMessage)> {
        block_on(self.server.receive(&ConnectionId(connection.to_owned()), text, now));
        self.take_deliveries()
    }

    /// Ends `connection`, and gives what the server delivered meanwhile.
    pub(crate) fn disconnect(&self, connection: &str, now: u64) -> Vec<(String, ServerMessage)> {
        block_on(self.server.disconnect(&ConnectionId(connection.to_owned()), now)).unwrap();
        self.take_deliveries()
    }

    /// Makes `connection` gone without its end reaching the server, as when
    /// API Gateway loses a `$disconnect`.
    pub(crate) fn lose(&self, connection: &str) {
        self.server.delivery.gone_connections.lock().unwrap().insert(connection.to_owned());
    }

    /// Makes `connection` end as the deployed server can see it end between
    /// the two writes of its `joinRoom`: gone, and forgotten, but still in
    /// its room's connections.
    pub(crate) fn end_while_joining(&self, connection: &str) {
        self.lose(connection);
        self.server.storage.forget_connection_left_in_its_room(&ConnectionId(connection.to_owned()));
    }

    /// Makes `connection` end as the deployed server can see it end between
    /// a nameplate's write and the record of the connection: gone, and
    /// forgotten when the server next records a nameplate for it.
    pub(crate) fn end_while_recording_a_nameplate(&self, connection: &str) {
        self.lose(connection);
        self.server.storage.end_connection_before_its_next_record(&ConnectionId(connection.to_owned()));
    }

    fn take_deliveries(&self) -> Vec<(String, ServerMessage)> {
        std::mem::take(&mut *self.server.delivery.deliveries.lock().unwrap())
    }
}
