//! The rooms of the helpers' support keys, through the relay server, where
//! the desktop app stays while it runs: the helper calls that come there,
//! and the signaling of remote support sessions.

pub(crate) mod arrived_helper_call;
pub(crate) mod helper_room;
pub(crate) mod helper_rooms;
pub(crate) mod room_connection;
pub(crate) mod room_link;
pub(crate) mod room_remote_support_session_signaling;
pub(crate) mod seen_helper_calls;
