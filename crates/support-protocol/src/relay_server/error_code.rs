use serde::{Deserialize, Serialize};

/// Why the relay server answered a message with an `error`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ErrorCode {
    /// The message is not one of the protocol's requests, or a second
    /// `joinRoom` of the connection.
    InvalidRequest,
    /// A `send` from a connection in no room.
    NotInRoom,
    /// The server failed.
    ServerError,
}
