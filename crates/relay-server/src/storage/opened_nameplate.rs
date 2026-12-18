use cyrano_support_protocol::Nameplate;

use crate::ConnectionId;

/// A nameplate that a connection has opened and that has not expired yet,
/// with the connection that joined it, if one has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenedNameplate {
    pub nameplate: Nameplate,
    pub opener: ConnectionId,
    pub joiner: Option<ConnectionId>,
    /// How many payloads of the opener wait for the joiner.
    pub waiting_payload_count: usize,
}

impl OpenedNameplate {
    /// The nameplate's other connection, for one of its two; `None` for a
    /// connection that is not one of them, or while nobody has joined.
    pub(crate) fn other_than(&self, connection_id: &ConnectionId) -> Option<&ConnectionId> {
        if *connection_id == self.opener {
            self.joiner.as_ref()
        } else if self.joiner.as_ref() == Some(connection_id) {
            Some(&self.opener)
        } else {
            None
        }
    }

    /// Whether `connection_id` opened or joined it.
    pub(crate) fn has_member(&self, connection_id: &ConnectionId) -> bool {
        *connection_id == self.opener || self.joiner.as_ref() == Some(connection_id)
    }

    /// Whether `connection_id` may join it: another connection opened it,
    /// and nobody has joined it.
    pub(crate) fn can_be_joined_by(&self, connection_id: &ConnectionId) -> bool {
        *connection_id != self.opener && self.joiner.is_none()
    }
}
