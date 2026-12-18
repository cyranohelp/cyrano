//! The limits of `docs/support-protocol.md`, and the server's own.

/// Requests an hour, per connection.
pub(crate) const REQUESTS_PER_HOUR: u32 = 1200;
/// Room messages an hour, per room, from all its connections.
pub(crate) const ROOM_MESSAGES_PER_HOUR: u32 = 2400;
/// Connections in one room: the desktop app and the helper's support apps.
pub(crate) const MAXIMUM_ROOM_CONNECTIONS: usize = 8;
/// How long a room lasts after a connection last joined it, in milliseconds:
/// longer than API Gateway lets the deployed server's connections last, 2
/// hours, so that a room past it holds only connections that have gone. It
/// then takes a joining connection alone in place of them, though no end of
/// theirs reached the server to take them out.
pub(crate) const ROOM_LIFETIME: u64 = 3 * 60 * 60 * 1000;
/// The longest room message, in bytes.
pub(crate) const MAXIMUM_ROOM_MESSAGE_LENGTH: usize = 16 * 1024;
/// The most payloads that a nameplate keeps for its joiner: pairing sends one
/// before the helper joins.
pub(crate) const MAXIMUM_WAITING_PAYLOADS: usize = 1;
/// The longest payload that a nameplate keeps for its joiner, in bytes:
/// pairing's first has under 2 KiB. The payload is kept in the nameplate's
/// item, which most requests about the nameplate read, so it bounds what
/// each of them costs.
pub(crate) const MAXIMUM_WAITING_PAYLOAD_LENGTH: usize = 4 * 1024;
/// The most nameplates that one connection may join over its life. Its
/// disconnection closes each of them one after another, which must end
/// within the function's time; a support app joins one per pairing attempt,
/// each after the helper typed a code.
pub(crate) const MAXIMUM_JOINED_NAMEPLATES: usize = 16;
pub(crate) const MILLISECONDS_PER_HOUR: u64 = 60 * 60 * 1000;
