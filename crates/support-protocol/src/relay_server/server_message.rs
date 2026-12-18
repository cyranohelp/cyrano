use serde::{Deserialize, Serialize};

use crate::{ErrorCode, Nameplate, RequestId, RoomMessage};

/// What the relay server sends a client, as JSON over its WebSocket: the
/// answer to a request, which repeats its `requestId`, or a message that the
/// server passes on its own.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum ServerMessage {
    RoomJoined {
        request_id: RequestId,
    },
    /// The room already has as many connections as it may.
    RoomFull {
        request_id: RequestId,
    },
    Sent {
        request_id: RequestId,
    },
    NameplateOpened {
        request_id: RequestId,
        nameplate: Nameplate,
    },
    /// The server found no free nameplate among those it drew, which does
    /// not prove that every one is open.
    NoNameplate {
        request_id: RequestId,
    },
    NameplateJoined {
        request_id: RequestId,
    },
    /// No connection has this nameplate open, or another already joined it.
    UnknownNameplate {
        request_id: RequestId,
    },
    NameplateSent {
        request_id: RequestId,
    },
    /// The answer to `closeNameplate`, with its `request_id`; or, with none,
    /// the other connection closed the nameplate or left.
    NameplateClosed {
        request_id: Option<RequestId>,
        nameplate: Nameplate,
    },
    /// The request is over a limit of requests or room messages an hour, or
    /// of payloads waiting for a nameplate's joiner.
    RateLimited {
        request_id: RequestId,
    },
    /// The request's room message or payload is over its limit of size.
    TooLarge {
        request_id: RequestId,
    },
    /// `request_id` is `None` when the message had no readable one.
    Error {
        request_id: Option<RequestId>,
        code: ErrorCode,
        message: String,
    },
    /// A room message from another connection of this connection's room.
    Message {
        message: RoomMessage,
    },
    /// A pairing payload from the nameplate's other connection.
    NameplatePayload {
        nameplate: Nameplate,
        payload: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_passed_room_message_has_only_its_type_and_message() {
        // Setup SUT
        let server_message = ServerMessage::Message { message: RoomMessage::from_bytes(vec![1]) };

        // Exercise
        let json = serde_json::to_string(&server_message).unwrap();

        // Verify
        assert_eq!(json, r#"{"type":"message","message":"AQ"}"#);
    }

    #[test]
    fn an_error_names_its_code_in_camel_case() {
        // Setup SUT
        let server_message = ServerMessage::Error {
            request_id: Some(RequestId(4)),
            code: ErrorCode::NotInRoom,
            message: "join a room first".to_owned(),
        };

        // Exercise
        let json = serde_json::to_string(&server_message).unwrap();

        // Verify
        assert_eq!(json, r#"{"type":"error","requestId":4,"code":"notInRoom","message":"join a room first"}"#);
    }
}
