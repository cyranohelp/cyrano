use cyrano_support_protocol::{ErrorCode, JoinToken, RequestId, RoomId, RoomMessage, ServerMessage};

use crate::relay_limits::{
    MAXIMUM_ROOM_CONNECTIONS, MAXIMUM_ROOM_MESSAGE_LENGTH, MILLISECONDS_PER_HOUR, ROOM_LIFETIME, ROOM_MESSAGES_PER_HOUR,
};
use crate::{ConnectionId, RelayDelivery, RelayServer, RelayStorage, RoomJoin, StorageFailure};

impl<Storage: RelayStorage, Delivery: RelayDelivery> RelayServer<Storage, Delivery> {
    /// `joinRoom`: puts the connection in the room of the join token, of
    /// which it keeps only the room ID, for as long as the connection lasts.
    pub(crate) async fn join_room(
        &self,
        connection_id: &ConnectionId,
        request_id: RequestId,
        join_token: &JoinToken,
        now: u64,
    ) -> Result<(), StorageFailure> {
        let room_id = join_token.room_id();
        let expires_at = now + ROOM_LIFETIME;
        let room_join =
            self.storage.join_room(connection_id, room_id, MAXIMUM_ROOM_CONNECTIONS, expires_at, now).await?;
        let answer = match room_join {
            RoomJoin::Joined => ServerMessage::RoomJoined { request_id },
            RoomJoin::Full => ServerMessage::RoomFull { request_id },
            RoomJoin::AlreadyInRoom => ServerMessage::Error {
                request_id: Some(request_id),
                code: ErrorCode::InvalidRequest,
                message: "the connection is already in a room".to_owned(),
            },
        };
        self.answer(connection_id, answer).await;
        Ok(())
    }

    /// `send`: passes the room message to every other connection of the
    /// connection's room, and keeps nothing. A connection that has gone
    /// without its end reaching the server leaves the room then, so that it
    /// does not fill it: through the room that the sender knows too, as the
    /// gone connection's own record may have lost it, or never had it.
    pub(crate) async fn send(
        &self,
        connection_id: &ConnectionId,
        room_id: Option<RoomId>,
        request_id: RequestId,
        room_message: RoomMessage,
        now: u64,
    ) -> Result<(), StorageFailure> {
        let Some(room_id) = room_id else {
            let message = "join a room first".to_owned();
            let error = ServerMessage::Error { request_id: Some(request_id), code: ErrorCode::NotInRoom, message };
            self.answer(connection_id, error).await;
            return Ok(());
        };
        if room_message.as_bytes().len() > MAXIMUM_ROOM_MESSAGE_LENGTH {
            self.answer(connection_id, ServerMessage::TooLarge { request_id }).await;
            return Ok(());
        }
        if self.storage.count_room_message(&room_id, now / MILLISECONDS_PER_HOUR).await? > ROOM_MESSAGES_PER_HOUR {
            self.answer(connection_id, ServerMessage::RateLimited { request_id }).await;
            return Ok(());
        }
        let passed_message = ServerMessage::Message { message: room_message };
        for room_connection_id in self.storage.room_connections(&room_id).await? {
            if room_connection_id != *connection_id
                && !self.delivery.deliver(&room_connection_id, &passed_message).await
            {
                self.disconnect(&room_connection_id, now).await?;
                self.storage.leave_room(&room_connection_id, &room_id).await?;
            }
        }
        self.answer(connection_id, ServerMessage::Sent { request_id }).await;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use cyrano_support_protocol::{ClientMessage, ErrorCode, JoinToken, RequestId, RoomMessage, ServerMessage};

    use crate::test_relay_server::TestRelayServer;

    fn send(request_id: u64, bytes: Vec<u8>) -> ClientMessage {
        ClientMessage::Send { request_id: RequestId(request_id), message: RoomMessage::from_bytes(bytes) }
    }

    #[test]
    fn joining_a_room_answers_room_joined() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        test_relay_server.connect("desktopApp", 1_000);

        // Exercise
        let join_room =
            ClientMessage::JoinRoom { request_id: RequestId(1), join_token: JoinToken::from_bytes([1; 32]) };
        let deliveries = test_relay_server.request("desktopApp", &join_room, 1_000);

        // Verify
        assert_eq!(deliveries, vec![("desktopApp".to_owned(), ServerMessage::RoomJoined { request_id: RequestId(1) })]);
    }

    #[test]
    fn joining_a_second_room_is_an_invalid_request() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        test_relay_server.connect_to_room("desktopApp", &JoinToken::from_bytes([1; 32]), 1_000);

        // Exercise
        let join_room =
            ClientMessage::JoinRoom { request_id: RequestId(2), join_token: JoinToken::from_bytes([2; 32]) };
        let deliveries = test_relay_server.request("desktopApp", &join_room, 1_000);

        // Verify
        assert!(matches!(
            &deliveries[..],
            [(_, ServerMessage::Error { request_id: Some(RequestId(2)), code: ErrorCode::InvalidRequest, .. })]
        ));
    }

    #[test]
    fn a_room_message_reaches_every_other_connection_of_the_room_but_not_its_sender() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        let join_token = JoinToken::from_bytes([1; 32]);
        test_relay_server.connect_to_room("desktopApp", &join_token, 1_000);
        test_relay_server.connect_to_room("phone", &join_token, 1_000);
        test_relay_server.connect_to_room("laptop", &join_token, 1_000);

        // Exercise
        let mut deliveries = test_relay_server.request("desktopApp", &send(1, vec![1, 2, 3]), 1_000);

        // Verify
        deliveries.sort_by(|first, second| first.0.cmp(&second.0));
        let passed_message = ServerMessage::Message { message: RoomMessage::from_bytes(vec![1, 2, 3]) };
        assert_eq!(
            deliveries,
            vec![
                ("desktopApp".to_owned(), ServerMessage::Sent { request_id: RequestId(1) }),
                ("laptop".to_owned(), passed_message.clone()),
                ("phone".to_owned(), passed_message),
            ]
        );
    }

    #[test]
    fn a_room_message_does_not_reach_another_room() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        test_relay_server.connect_to_room("desktopApp", &JoinToken::from_bytes([1; 32]), 1_000);
        test_relay_server.connect_to_room("stranger", &JoinToken::from_bytes([2; 32]), 1_000);

        // Exercise
        let deliveries = test_relay_server.request("desktopApp", &send(1, vec![1, 2, 3]), 1_000);

        // Verify
        assert_eq!(deliveries, vec![("desktopApp".to_owned(), ServerMessage::Sent { request_id: RequestId(1) })]);
    }

    #[test]
    fn a_room_message_does_not_reach_a_connection_that_left() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        let join_token = JoinToken::from_bytes([1; 32]);
        test_relay_server.connect_to_room("desktopApp", &join_token, 1_000);
        test_relay_server.connect_to_room("phone", &join_token, 1_000);
        test_relay_server.disconnect("phone", 1_000);

        // Exercise
        let deliveries = test_relay_server.request("desktopApp", &send(1, vec![1, 2, 3]), 1_000);

        // Verify
        assert_eq!(deliveries, vec![("desktopApp".to_owned(), ServerMessage::Sent { request_id: RequestId(1) })]);
    }

    #[test]
    fn sending_from_a_connection_in_no_room_answers_not_in_room() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        test_relay_server.connect("desktopApp", 1_000);

        // Exercise
        let deliveries = test_relay_server.request("desktopApp", &send(1, vec![1, 2, 3]), 1_000);

        // Verify
        assert!(matches!(
            &deliveries[..],
            [(_, ServerMessage::Error { request_id: Some(RequestId(1)), code: ErrorCode::NotInRoom, .. })]
        ));
    }

    #[test]
    fn a_room_message_over_16_kib_is_too_large() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        test_relay_server.connect_to_room("desktopApp", &JoinToken::from_bytes([1; 32]), 1_000);

        // Exercise
        let deliveries = test_relay_server.request("desktopApp", &send(1, vec![0; 16 * 1024 + 1]), 1_000);

        // Verify
        assert_eq!(deliveries, vec![("desktopApp".to_owned(), ServerMessage::TooLarge { request_id: RequestId(1) })]);
    }

    #[test]
    fn the_ninth_connection_of_a_room_finds_it_full() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        let join_token = JoinToken::from_bytes([1; 32]);
        for connection_number in 0..8 {
            test_relay_server.connect_to_room(&format!("device-{connection_number}"), &join_token, 1_000);
        }
        test_relay_server.connect("device-8", 1_000);

        // Exercise
        let join_room = ClientMessage::JoinRoom { request_id: RequestId(1), join_token };
        let deliveries = test_relay_server.request("device-8", &join_room, 1_000);

        // Verify
        assert_eq!(deliveries, vec![("device-8".to_owned(), ServerMessage::RoomFull { request_id: RequestId(1) })]);
    }

    #[test]
    fn a_full_room_takes_a_connection_again_once_one_left() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        let join_token = JoinToken::from_bytes([1; 32]);
        for connection_number in 0..8 {
            test_relay_server.connect_to_room(&format!("device-{connection_number}"), &join_token, 1_000);
        }
        test_relay_server.connect("device-8", 1_000);
        test_relay_server.disconnect("device-0", 1_000);

        // Exercise
        let join_room = ClientMessage::JoinRoom { request_id: RequestId(1), join_token };
        let deliveries = test_relay_server.request("device-8", &join_room, 1_000);

        // Verify
        assert_eq!(deliveries, vec![("device-8".to_owned(), ServerMessage::RoomJoined { request_id: RequestId(1) })]);
    }

    #[test]
    fn a_connection_gone_without_its_end_leaves_its_full_room_once_a_message_cannot_reach_it() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        let join_token = JoinToken::from_bytes([1; 32]);
        for connection_number in 0..8 {
            test_relay_server.connect_to_room(&format!("device-{connection_number}"), &join_token, 1_000);
        }
        test_relay_server.connect("device-8", 1_000);
        test_relay_server.lose("device-1");

        // Exercise
        test_relay_server.request("device-0", &send(1, vec![1, 2, 3]), 1_000);
        let join_room = ClientMessage::JoinRoom { request_id: RequestId(2), join_token };
        let deliveries = test_relay_server.request("device-8", &join_room, 1_000);

        // Verify
        assert_eq!(deliveries, vec![("device-8".to_owned(), ServerMessage::RoomJoined { request_id: RequestId(2) })]);
    }

    #[test]
    fn a_connection_that_ended_while_joining_leaves_its_full_room_once_a_message_cannot_reach_it() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        let join_token = JoinToken::from_bytes([1; 32]);
        for connection_number in 0..8 {
            test_relay_server.connect_to_room(&format!("device-{connection_number}"), &join_token, 1_000);
        }
        test_relay_server.connect("device-8", 1_000);
        test_relay_server.end_while_joining("device-1");

        // Exercise
        test_relay_server.request("device-0", &send(1, vec![1, 2, 3]), 1_000);
        let join_room = ClientMessage::JoinRoom { request_id: RequestId(2), join_token };
        let deliveries = test_relay_server.request("device-8", &join_room, 1_000);

        // Verify
        assert_eq!(deliveries, vec![("device-8".to_owned(), ServerMessage::RoomJoined { request_id: RequestId(2) })]);
    }

    #[test]
    fn a_room_full_of_connections_gone_without_their_end_takes_one_again_once_its_lifetime_has_passed() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        let join_token = JoinToken::from_bytes([1; 32]);
        for connection_number in 0..8 {
            let connection = format!("device-{connection_number}");
            test_relay_server.connect_to_room(&connection, &join_token, 1_000);
            test_relay_server.lose(&connection);
        }
        test_relay_server.connect("device-8", 10_801_000);

        // Exercise
        let join_room = ClientMessage::JoinRoom { request_id: RequestId(1), join_token };
        let deliveries = test_relay_server.request("device-8", &join_room, 10_801_000);

        // Verify
        assert_eq!(deliveries, vec![("device-8".to_owned(), ServerMessage::RoomJoined { request_id: RequestId(1) })]);
    }

    #[test]
    fn a_full_room_still_refuses_a_connection_before_its_lifetime_has_passed() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        let join_token = JoinToken::from_bytes([1; 32]);
        for connection_number in 0..8 {
            let connection = format!("device-{connection_number}");
            test_relay_server.connect_to_room(&connection, &join_token, 1_000);
            test_relay_server.lose(&connection);
        }
        test_relay_server.connect("device-8", 10_800_999);

        // Exercise
        let join_room = ClientMessage::JoinRoom { request_id: RequestId(1), join_token };
        let deliveries = test_relay_server.request("device-8", &join_room, 10_800_999);

        // Verify
        assert_eq!(deliveries, vec![("device-8".to_owned(), ServerMessage::RoomFull { request_id: RequestId(1) })]);
    }

    #[test]
    fn the_lifetime_of_a_full_room_runs_from_the_connection_that_joined_it_last() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        let join_token = JoinToken::from_bytes([1; 32]);
        for connection_number in 0..7 {
            let connection = format!("device-{connection_number}");
            test_relay_server.connect_to_room(&connection, &join_token, 1_000);
            test_relay_server.lose(&connection);
        }
        test_relay_server.connect_to_room("device-7", &join_token, 3_600_000);
        test_relay_server.connect("device-8", 10_801_000);

        // Exercise
        let join_room = ClientMessage::JoinRoom { request_id: RequestId(1), join_token };
        let deliveries = test_relay_server.request("device-8", &join_room, 10_801_000);

        // Verify
        assert_eq!(deliveries, vec![("device-8".to_owned(), ServerMessage::RoomFull { request_id: RequestId(1) })]);
    }

    #[test]
    fn a_room_taken_again_once_its_lifetime_has_passed_keeps_none_of_its_gone_connections() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        let join_token = JoinToken::from_bytes([1; 32]);
        for connection_number in 0..8 {
            let connection = format!("device-{connection_number}");
            test_relay_server.connect_to_room(&connection, &join_token, 1_000);
            test_relay_server.lose(&connection);
        }
        test_relay_server.connect_to_room("device-8", &join_token, 10_801_000);
        test_relay_server.connect("device-9", 10_801_000);

        // Exercise
        let join_room = ClientMessage::JoinRoom { request_id: RequestId(1), join_token };
        let deliveries = test_relay_server.request("device-9", &join_room, 10_801_000);

        // Verify
        assert_eq!(deliveries, vec![("device-9".to_owned(), ServerMessage::RoomJoined { request_id: RequestId(1) })]);
    }

    #[test]
    fn a_room_past_its_lifetime_that_is_not_full_keeps_none_of_its_gone_connections() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        let join_token = JoinToken::from_bytes([1; 32]);
        for connection_number in 0..7 {
            let connection = format!("device-{connection_number}");
            test_relay_server.connect_to_room(&connection, &join_token, 1_000);
            test_relay_server.lose(&connection);
        }
        test_relay_server.connect_to_room("device-7", &join_token, 10_801_000);
        test_relay_server.connect("device-8", 10_801_000);

        // Exercise
        let join_room = ClientMessage::JoinRoom { request_id: RequestId(1), join_token };
        let deliveries = test_relay_server.request("device-8", &join_room, 10_801_000);

        // Verify
        assert_eq!(deliveries, vec![("device-8".to_owned(), ServerMessage::RoomJoined { request_id: RequestId(1) })]);
    }

    #[test]
    fn the_2401st_room_message_of_a_room_in_an_hour_is_rate_limited() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        let join_token = JoinToken::from_bytes([1; 32]);
        let senders = ["desktopApp", "phone", "laptop", "tablet"];
        for sender in senders {
            test_relay_server.connect_to_room(sender, &join_token, 3_600_000);
        }
        for request_number in 0..2400 {
            test_relay_server.request(senders[request_number % 3], &send(request_number as u64, vec![1]), 3_600_000);
        }

        // Exercise
        let deliveries = test_relay_server.request("tablet", &send(2400, vec![1]), 7_199_999);

        // Verify
        assert_eq!(deliveries, vec![("tablet".to_owned(), ServerMessage::RateLimited { request_id: RequestId(2400) })]);
    }
}
