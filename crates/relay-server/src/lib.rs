//! The relay server of `docs/support-protocol.md`, apart from its transport:
//! [`RelayServer`] handles each connection's messages, keeps its state
//! through a [`RelayStorage`] and sends through a [`RelayDelivery`].
//! [`LocalRelayServer`], the local WebSocket server of development and tests,
//! keeps the state in memory; `cyrano-lambda-relay-server` runs it on AWS.

mod connection_id;
mod local;
mod random_nameplate;
mod relay_delivery;
mod relay_limits;
mod relay_server;
mod requests;
mod storage;
#[cfg(test)]
mod test_relay_server;

pub use connection_id::ConnectionId;
pub use local::local_relay_server::LocalRelayServer;
pub use relay_delivery::RelayDelivery;
pub use relay_server::RelayServer;
pub use storage::joined_nameplate_recording::JoinedNameplateRecording;
pub use storage::opened_nameplate::OpenedNameplate;
pub use storage::opened_nameplate_recording::OpenedNameplateRecording;
pub use storage::relay_storage::RelayStorage;
pub use storage::room_join::RoomJoin;
pub use storage::storage_failure::StorageFailure;
pub use storage::stored_connection::StoredConnection;
pub use storage::waiting_payload_addition::WaitingPayloadAddition;
