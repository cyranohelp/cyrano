use cyrano_support_protocol::{ClientMessage, ErrorCode, Nameplate, RequestId, ServerMessage};

use crate::random_nameplate::random_nameplate;
use crate::relay_limits::{MILLISECONDS_PER_HOUR, REQUESTS_PER_HOUR};
use crate::{ConnectionId, RelayDelivery, RelayStorage, StorageFailure, StoredConnection};

/// The relay server of `docs/support-protocol.md`, whatever its transport:
/// it handles each connection's messages, keeps its state in `Storage`, and
/// sends its answers and the messages it passes through `Delivery`. Times
/// are milliseconds since the Unix epoch, which the transport reads from its
/// clock.
pub struct RelayServer<Storage, Delivery> {
    pub(crate) storage: Storage,
    pub(crate) delivery: Delivery,
    /// Draws the nameplate that opening tries next: at random, or as a test
    /// scripts it.
    pub(crate) draw_nameplate: Box<dyn Fn() -> Nameplate + Send + Sync>,
}

impl<Storage: RelayStorage, Delivery: RelayDelivery> RelayServer<Storage, Delivery> {
    pub fn new(storage: Storage, delivery: Delivery) -> Self {
        Self { storage, delivery, draw_nameplate: Box::new(random_nameplate) }
    }

    /// A new connection, in no room.
    pub async fn connect(&self, connection_id: &ConnectionId, now: u64) -> Result<(), StorageFailure> {
        self.storage.put_connection(connection_id, now).await
    }

    /// Handles one text message of the connection, and answers it.
    pub async fn receive(&self, connection_id: &ConnectionId, text: &str, now: u64) {
        let client_message = match serde_json::from_str::<ClientMessage>(text) {
            Ok(client_message) => client_message,
            Err(error) => {
                let request_id = readable_request_id(text);
                let message = format!("not a request of the support protocol: {error}");
                self.answer(
                    connection_id,
                    ServerMessage::Error { request_id, code: ErrorCode::InvalidRequest, message },
                )
                .await;
                return;
            }
        };
        let request_id = client_message.request_id();
        if let Err(failure) = self.handle(connection_id, client_message, now).await {
            eprintln!("cyrano-relay-server: a request failed: {failure}");
            let message = "the server failed".to_owned();
            self.answer(
                connection_id,
                ServerMessage::Error { request_id: Some(request_id), code: ErrorCode::ServerError, message },
            )
            .await;
        }
    }

    /// The connection has ended: forgets it, takes it out of its room, and
    /// closes the nameplates it opened or joined, which its own record
    /// names. It forgets it first, which gives the record: a request of the
    /// connection that records a nameplate after that finds it ended, and
    /// closes the nameplate itself. It tries both the room and the
    /// nameplates even when one fails: a nameplate that it cannot close
    /// expires on its own.
    pub async fn disconnect(&self, connection_id: &ConnectionId, now: u64) -> Result<(), StorageFailure> {
        let Some(connection) = self.storage.delete_connection(connection_id).await? else {
            return Ok(());
        };
        let room_left = match &connection.room_id {
            Some(room_id) => self.storage.leave_room(connection_id, room_id).await,
            None => Ok(()),
        };
        let nameplates_closed = self.close_nameplates_of(connection_id, &connection, now).await;
        room_left.and(nameplates_closed)
    }

    /// Closes each nameplate that the connection's record names, if the
    /// connection still opened or joined it: the record may name one that
    /// another connection opened again since.
    async fn close_nameplates_of(
        &self,
        connection_id: &ConnectionId,
        connection: &StoredConnection,
        now: u64,
    ) -> Result<(), StorageFailure> {
        for nameplate in connection.opened_nameplate.iter().chain(&connection.joined_nameplates) {
            self.close_nameplate_of(connection_id, *nameplate, now).await?;
        }
        Ok(())
    }

    /// Sends an answer, or a message that the server passes on its own. A
    /// connection that has gone cannot receive it, and needs nothing else.
    pub(crate) async fn answer(&self, connection_id: &ConnectionId, message: ServerMessage) {
        self.delivery.deliver(connection_id, &message).await;
    }

    async fn handle(
        &self,
        connection_id: &ConnectionId,
        client_message: ClientMessage,
        now: u64,
    ) -> Result<(), StorageFailure> {
        // The transport ends a connection apart from its messages: one may
        // still arrive after its end, and there is nobody to answer.
        let Some(connection) = self.storage.connection(connection_id).await? else {
            return Ok(());
        };
        let request_id = client_message.request_id();
        if !self.within_request_limit(connection_id, request_id, now).await? {
            return Ok(());
        }
        match client_message {
            ClientMessage::JoinRoom { request_id, join_token } => {
                self.join_room(connection_id, request_id, &join_token, now).await
            }
            ClientMessage::Send { request_id, message } => {
                self.send(connection_id, connection.room_id, request_id, message, now).await
            }
            ClientMessage::OpenNameplate { request_id } => self.open_nameplate(connection_id, request_id, now).await,
            ClientMessage::JoinNameplate { request_id, nameplate } => {
                let joined_nameplate_count = connection.joined_nameplates.len();
                self.join_nameplate(connection_id, joined_nameplate_count, request_id, nameplate, now).await
            }
            ClientMessage::SendNameplate { request_id, nameplate, payload } => {
                self.send_nameplate(connection_id, request_id, nameplate, payload, now).await
            }
            ClientMessage::CloseNameplate { request_id, nameplate } => {
                self.close_nameplate(connection_id, request_id, nameplate, now).await
            }
        }
    }

    /// Counts the request against the connection's hour: `false`, once
    /// answered `rateLimited`, for one over the limit.
    async fn within_request_limit(
        &self,
        connection_id: &ConnectionId,
        request_id: RequestId,
        now: u64,
    ) -> Result<bool, StorageFailure> {
        let count = self.storage.count_request(connection_id, now / MILLISECONDS_PER_HOUR).await?;
        if count > REQUESTS_PER_HOUR {
            self.answer(connection_id, ServerMessage::RateLimited { request_id }).await;
            return Ok(false);
        }
        Ok(true)
    }
}

/// The `requestId` of a message that is not a request, if it has a number
/// there.
fn readable_request_id(text: &str) -> Option<RequestId> {
    let value = serde_json::from_str::<serde_json::Value>(text).ok()?;
    value.get("requestId")?.as_u64().map(RequestId)
}

#[cfg(test)]
mod tests {
    use cyrano_support_protocol::{ClientMessage, ErrorCode, Nameplate, RequestId, ServerMessage};

    use crate::test_relay_server::TestRelayServer;

    #[test]
    fn a_message_that_is_not_json_is_an_invalid_request_without_a_request_id() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        test_relay_server.connect("a", 1_000);

        // Exercise
        let deliveries = test_relay_server.receive_text("a", "hello", 1_000);

        // Verify
        assert!(matches!(
            &deliveries[..],
            [(_, ServerMessage::Error { request_id: None, code: ErrorCode::InvalidRequest, .. })]
        ));
    }

    #[test]
    fn a_request_of_an_unknown_type_is_an_invalid_request_with_its_request_id() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        test_relay_server.connect("a", 1_000);

        // Exercise
        let deliveries = test_relay_server.receive_text("a", r#"{"type":"listRooms","requestId":7}"#, 1_000);

        // Verify
        assert!(matches!(
            &deliveries[..],
            [(_, ServerMessage::Error { request_id: Some(RequestId(7)), code: ErrorCode::InvalidRequest, .. })]
        ));
    }

    #[test]
    fn a_request_after_the_connection_ended_is_not_answered() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        test_relay_server.connect("a", 1_000);
        test_relay_server.disconnect("a", 1_000);

        // Exercise
        let deliveries = test_relay_server.request(
            "a",
            &ClientMessage::JoinNameplate { request_id: RequestId(1), nameplate: Nameplate::new(7).unwrap() },
            1_000,
        );

        // Verify
        assert_eq!(deliveries, Vec::new());
    }

    #[test]
    fn the_1201st_request_of_a_connection_in_an_hour_is_rate_limited() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        test_relay_server.connect("a", 3_600_000);
        for request_number in 1..=1200 {
            test_relay_server.request(
                "a",
                &ClientMessage::JoinNameplate {
                    request_id: RequestId(request_number),
                    nameplate: Nameplate::new(7).unwrap(),
                },
                3_600_000,
            );
        }

        // Exercise
        let deliveries = test_relay_server.request(
            "a",
            &ClientMessage::JoinNameplate { request_id: RequestId(1201), nameplate: Nameplate::new(7).unwrap() },
            7_199_999,
        );

        // Verify
        assert_eq!(deliveries, vec![("a".to_owned(), ServerMessage::RateLimited { request_id: RequestId(1201) })]);
    }

    #[test]
    fn another_connection_is_answered_while_one_is_rate_limited() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        test_relay_server.connect("a", 3_600_000);
        test_relay_server.connect("b", 3_600_000);
        for request_number in 1..=1201 {
            test_relay_server.request(
                "a",
                &ClientMessage::JoinNameplate {
                    request_id: RequestId(request_number),
                    nameplate: Nameplate::new(7).unwrap(),
                },
                3_600_000,
            );
        }

        // Exercise
        let deliveries = test_relay_server.request(
            "b",
            &ClientMessage::JoinNameplate { request_id: RequestId(1), nameplate: Nameplate::new(7).unwrap() },
            3_600_000,
        );

        // Verify
        assert_eq!(deliveries, vec![("b".to_owned(), ServerMessage::UnknownNameplate { request_id: RequestId(1) })]);
    }

    #[test]
    fn the_requests_of_a_new_hour_are_answered_again() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        test_relay_server.connect("a", 3_600_000);
        for request_number in 1..=1201 {
            test_relay_server.request(
                "a",
                &ClientMessage::JoinNameplate {
                    request_id: RequestId(request_number),
                    nameplate: Nameplate::new(7).unwrap(),
                },
                3_600_000,
            );
        }

        // Exercise
        let deliveries = test_relay_server.request(
            "a",
            &ClientMessage::JoinNameplate { request_id: RequestId(1202), nameplate: Nameplate::new(7).unwrap() },
            7_200_000,
        );

        // Verify
        assert_eq!(deliveries, vec![("a".to_owned(), ServerMessage::UnknownNameplate { request_id: RequestId(1202) })]);
    }
}
