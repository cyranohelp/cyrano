use std::future::Future;

use cyrano_support_protocol::ServerMessage;

use crate::ConnectionId;

/// How the relay server sends a message to one connection: API Gateway's
/// Management API, or the local server's sockets.
pub trait RelayDelivery: Send + Sync {
    /// Sends `message` to the connection: `false` when the connection has
    /// gone, which the transport may not have told the server. Another
    /// failure to send says nothing of the connection, and gives `true`.
    fn deliver(&self, connection_id: &ConnectionId, message: &ServerMessage) -> impl Future<Output = bool> + Send;
}
