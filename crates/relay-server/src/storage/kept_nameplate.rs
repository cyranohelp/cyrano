use cyrano_support_protocol::Nameplate;

use crate::{ConnectionId, OpenedNameplate};

/// A nameplate as the in-memory storage keeps it, until another connection
/// claims it once it has expired, or it closes.
pub(crate) struct KeptNameplate {
    pub(crate) opener: ConnectionId,
    pub(crate) joiner: Option<ConnectionId>,
    pub(crate) waiting_payloads: Vec<String>,
    pub(crate) expires_at: u64,
}

impl KeptNameplate {
    /// Whether it has not expired by `now`.
    pub(crate) fn is_open(&self, now: u64) -> bool {
        self.expires_at > now
    }

    /// Whether `connection_id` opened or joined it.
    pub(crate) fn has_member(&self, connection_id: &ConnectionId) -> bool {
        self.opener == *connection_id || self.joiner.as_ref() == Some(connection_id)
    }

    /// It as the storage gives it.
    pub(crate) fn opened(&self, nameplate: Nameplate) -> OpenedNameplate {
        OpenedNameplate {
            nameplate,
            opener: self.opener.clone(),
            joiner: self.joiner.clone(),
            waiting_payload_count: self.waiting_payloads.len(),
        }
    }
}
