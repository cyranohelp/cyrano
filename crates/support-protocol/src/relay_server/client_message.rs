use serde::{Deserialize, Serialize};

use crate::{JoinToken, Nameplate, RequestId, RoomMessage};

/// A request that a client sends the relay server, as JSON over its
/// WebSocket. Its answer is a [`crate::ServerMessage`] with the same
/// `requestId`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum ClientMessage {
    /// Joins the room of the join token, for as long as the connection lasts.
    /// Answers `roomJoined`, or `roomFull`.
    JoinRoom { request_id: RequestId, join_token: JoinToken },
    /// Passes a room message to the room's other connections. Answers `sent`.
    Send { request_id: RequestId, message: RoomMessage },
    /// Answers `nameplateOpened`, or `noNameplate`.
    OpenNameplate { request_id: RequestId },
    /// Answers `nameplateJoined`, or `unknownNameplate`.
    JoinNameplate { request_id: RequestId, nameplate: Nameplate },
    /// Passes a pairing payload to the other connection of the nameplate.
    /// Answers `nameplateSent`.
    SendNameplate { request_id: RequestId, nameplate: Nameplate, payload: String },
    /// Answers `nameplateClosed`.
    CloseNameplate { request_id: RequestId, nameplate: Nameplate },
}

impl ClientMessage {
    /// The longest message of a client, in bytes, in the one frame that
    /// carries it: browsers send a message in one frame, and API Gateway
    /// takes frames of 32 KiB.
    pub const MAXIMUM_FRAME_LENGTH: usize = 32 * 1024;
    /// The longest payload of `sendNameplate`, in bytes of its text: a
    /// nameplate keeps the payloads that wait for its joiner.
    pub const MAXIMUM_PAYLOAD_LENGTH: usize = 16 * 1024;

    pub fn request_id(&self) -> RequestId {
        match self {
            Self::JoinRoom { request_id, .. }
            | Self::Send { request_id, .. }
            | Self::OpenNameplate { request_id }
            | Self::JoinNameplate { request_id, .. }
            | Self::SendNameplate { request_id, .. }
            | Self::CloseNameplate { request_id, .. } => *request_id,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_join_room_names_its_fields_in_camel_case() {
        // Setup SUT
        let json = r#"{"type":"joinRoom","requestId":3,"joinToken":"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"}"#;

        // Exercise
        let client_message: ClientMessage = serde_json::from_str(json).unwrap();

        // Verify
        assert_eq!(serde_json::to_string(&client_message).unwrap(), json);
    }

    #[test]
    fn a_request_of_an_unknown_type_is_refused() {
        // Exercise and verify
        assert!(serde_json::from_str::<ClientMessage>(r#"{"type":"listRooms","requestId":1}"#).is_err());
    }
}
