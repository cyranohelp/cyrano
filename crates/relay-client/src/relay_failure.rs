use std::fmt;

use cyrano_support_protocol::ErrorCode;

/// Why a request to the relay server failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RelayFailure {
    /// The server cannot be reached, the connection has closed, or the server
    /// did not answer in time, with a message for the developer. A new
    /// connection must join its room again.
    Connection(String),
    /// The server answered `error`.
    Refused { code: ErrorCode, message: String },
    /// The connection has made too many requests this hour, its room has
    /// passed too many room messages, or the nameplate keeps as many
    /// payloads for its joiner as it may.
    RateLimited,
    /// The room message or the payload is over its limit of size, or the
    /// request would not fit in one frame.
    TooLarge,
    /// The room already has as many connections as it may.
    RoomFull,
    /// The server answered what the request does not expect.
    UnexpectedAnswer(String),
}

impl fmt::Display for RelayFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Connection(message) => write!(formatter, "the relay server: {message}"),
            Self::Refused { code, message } => write!(formatter, "the relay server refused: {code:?}: {message}"),
            Self::RateLimited => {
                formatter.write_str("the relay server: too many requests, room messages or waiting payloads")
            }
            Self::TooLarge => formatter.write_str("the relay server: the request is too large"),
            Self::RoomFull => formatter.write_str("the relay server: the room is full"),
            Self::UnexpectedAnswer(answer) => write!(formatter, "the relay server answered unexpectedly: {answer}"),
        }
    }
}

impl std::error::Error for RelayFailure {}
