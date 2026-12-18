use std::collections::HashSet;

use crate::ConnectionId;

/// A room as the in-memory storage keeps it, until its last connection
/// leaves.
#[derive(Default)]
pub(crate) struct KeptRoom {
    pub(crate) connections: HashSet<ConnectionId>,
    pub(crate) expires_at: u64,
}

impl KeptRoom {
    /// Adds the connection, and keeps the room until `expires_at`, unless it
    /// has `maximum_connections` and has not expired by `now`: `false`,
    /// changing nothing, then. A room that has expired holds only
    /// connections that have gone, and keeps the connection alone.
    pub(crate) fn take(
        &mut self,
        connection_id: &ConnectionId,
        maximum_connections: usize,
        expires_at: u64,
        now: u64,
    ) -> bool {
        if self.expires_at <= now {
            self.connections.clear();
        } else if self.connections.len() >= maximum_connections {
            return false;
        }
        self.connections.insert(connection_id.clone());
        self.expires_at = expires_at;
        true
    }
}
