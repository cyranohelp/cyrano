//! The requests that the desktop app makes, each with its expected answer.

use cyrano_support_protocol::{ClientMessage, JoinToken, Nameplate, RoomMessage, ServerMessage};

use crate::{RelayClient, RelayFailure};

impl RelayClient {
    /// Joins the room of `join_token`, for as long as the connection lasts.
    /// It fails with [`RelayFailure::RoomFull`] when the room has no space
    /// left.
    pub fn join_room(&self, join_token: &JoinToken) -> Result<(), RelayFailure> {
        let join_token = join_token.clone();
        let answer = self.request(|request_id| ClientMessage::JoinRoom { request_id, join_token })?;
        if let ServerMessage::RoomFull { .. } = answer {
            return Err(RelayFailure::RoomFull);
        }
        let ServerMessage::RoomJoined { .. } = answer else {
            return Err(unexpected(&answer));
        };
        Ok(())
    }

    /// Passes a room message to the room's other connections.
    pub fn send(&self, room_message: RoomMessage) -> Result<(), RelayFailure> {
        let answer = self.request(|request_id| ClientMessage::Send { request_id, message: room_message })?;
        let ServerMessage::Sent { .. } = answer else {
            return Err(unexpected(&answer));
        };
        Ok(())
    }

    /// Opens a nameplate for 10 minutes: `None` when the server found none
    /// free.
    pub fn open_nameplate(&self) -> Result<Option<Nameplate>, RelayFailure> {
        let answer = self.request(|request_id| ClientMessage::OpenNameplate { request_id })?;
        if let ServerMessage::NoNameplate { .. } = answer {
            return Ok(None);
        }
        let ServerMessage::NameplateOpened { nameplate, .. } = answer else {
            return Err(unexpected(&answer));
        };
        Ok(Some(nameplate))
    }

    /// Joins the nameplate that another connection opened: `false` when
    /// nobody has it open, or another connection joined it first. The
    /// payloads that waited follow as [`crate::PassedMessage`]s.
    pub fn join_nameplate(&self, nameplate: Nameplate) -> Result<bool, RelayFailure> {
        let answer = self.request(|request_id| ClientMessage::JoinNameplate { request_id, nameplate })?;
        if let ServerMessage::UnknownNameplate { .. } = answer {
            return Ok(false);
        }
        let ServerMessage::NameplateJoined { .. } = answer else {
            return Err(unexpected(&answer));
        };
        Ok(true)
    }

    /// Passes a pairing payload to the nameplate's other connection: `false`
    /// when the nameplate is no longer open.
    pub fn send_nameplate(&self, nameplate: Nameplate, payload: String) -> Result<bool, RelayFailure> {
        let answer = self.request(|request_id| ClientMessage::SendNameplate { request_id, nameplate, payload })?;
        if let ServerMessage::UnknownNameplate { .. } = answer {
            return Ok(false);
        }
        let ServerMessage::NameplateSent { .. } = answer else {
            return Err(unexpected(&answer));
        };
        Ok(true)
    }

    /// Closes the nameplate, which tells its other connection.
    pub fn close_nameplate(&self, nameplate: Nameplate) -> Result<(), RelayFailure> {
        let answer = self.request(|request_id| ClientMessage::CloseNameplate { request_id, nameplate })?;
        let ServerMessage::NameplateClosed { .. } = answer else {
            return Err(unexpected(&answer));
        };
        Ok(())
    }
}

fn unexpected(answer: &ServerMessage) -> RelayFailure {
    RelayFailure::UnexpectedAnswer(format!("{answer:?}"))
}

/// Against a local relay server in the test's process, on a free port.
#[cfg(test)]
mod tests {
    use std::time::Duration;

    use cyrano_relay_server::LocalRelayServer;
    use cyrano_support_protocol::ErrorCode;

    use super::*;
    use crate::PassedMessage;

    fn start_local_relay_server() -> LocalRelayServer {
        LocalRelayServer::start("127.0.0.1:0".parse().unwrap()).unwrap()
    }

    #[test]
    fn joining_a_second_room_is_refused() {
        // Setup SUT
        let local_relay_server = start_local_relay_server();
        let relay_client = RelayClient::connect(local_relay_server.url()).unwrap();
        relay_client.join_room(&JoinToken::from_bytes([1; 32])).unwrap();

        // Exercise
        let joined = relay_client.join_room(&JoinToken::from_bytes([2; 32]));

        // Verify
        assert!(matches!(joined, Err(RelayFailure::Refused { code: ErrorCode::InvalidRequest, .. })));
    }

    #[test]
    fn sending_before_joining_a_room_is_refused() {
        // Setup SUT
        let local_relay_server = start_local_relay_server();
        let relay_client = RelayClient::connect(local_relay_server.url()).unwrap();

        // Exercise
        let sent = relay_client.send(RoomMessage::from_bytes(vec![1]));

        // Verify
        assert!(matches!(sent, Err(RelayFailure::Refused { code: ErrorCode::NotInRoom, .. })));
    }

    #[test]
    fn joining_a_nameplate_passes_the_payloads_that_waited() {
        // Setup SUT
        let local_relay_server = start_local_relay_server();
        let opener_client = RelayClient::connect(local_relay_server.url()).unwrap();
        let joiner_client = RelayClient::connect(local_relay_server.url()).unwrap();
        let nameplate = opener_client.open_nameplate().unwrap().unwrap();
        opener_client.send_nameplate(nameplate, "start".to_owned()).unwrap();

        // Exercise
        let joined = joiner_client.join_nameplate(nameplate).unwrap();
        let passed_message = joiner_client.receive(Duration::from_secs(5)).unwrap();

        // Verify
        assert_eq!(
            (joined, passed_message),
            (true, Some(PassedMessage::NameplatePayload { nameplate, payload: "start".to_owned() }))
        );
    }

    #[test]
    fn a_payload_that_json_escapes_past_one_frame_is_too_large() {
        // Setup SUT
        let local_relay_server = start_local_relay_server();
        let opener_client = RelayClient::connect(local_relay_server.url()).unwrap();
        let nameplate = opener_client.open_nameplate().unwrap().unwrap();

        // Exercise
        // 16 KiB of quotes, which JSON escapes into 32 KiB and more.
        let sent = opener_client.send_nameplate(nameplate, "\"".repeat(16 * 1024));

        // Verify
        assert!(matches!(sent, Err(RelayFailure::TooLarge)));
    }

    #[test]
    fn closing_a_nameplate_tells_the_other_connection() {
        // Setup SUT
        let local_relay_server = start_local_relay_server();
        let opener_client = RelayClient::connect(local_relay_server.url()).unwrap();
        let joiner_client = RelayClient::connect(local_relay_server.url()).unwrap();
        let nameplate = opener_client.open_nameplate().unwrap().unwrap();
        joiner_client.join_nameplate(nameplate).unwrap();

        // Exercise
        opener_client.close_nameplate(nameplate).unwrap();
        let passed_message = joiner_client.receive(Duration::from_secs(5)).unwrap();

        // Verify
        assert_eq!(passed_message, Some(PassedMessage::NameplateClosed { nameplate }));
    }
}
