use std::fmt;

/// The identifier of one client's WebSocket connection, which its transport
/// gives it: API Gateway's connection ID, or the local server's counter.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ConnectionId(pub String);

impl fmt::Display for ConnectionId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}
