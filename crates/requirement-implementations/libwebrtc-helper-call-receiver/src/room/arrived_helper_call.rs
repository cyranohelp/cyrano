use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use cyrano_support_protocol::HelperCallId;

/// A fresh helper call that came in the room of a helper, not yet taken
/// by the AI support session.
pub(crate) struct ArrivedHelperCall {
    /// The helper whose room it came in: whose support key sealed it.
    pub(crate) helper_id: String,
    pub(crate) helper_call_id: HelperCallId,
    /// When it came in the room, from which it waits to be taken.
    pub(crate) arrived_at: Instant,
    /// Whether the helper hung up, which the room sets when their `hangUp`
    /// comes.
    pub(crate) hung_up: Arc<AtomicBool>,
}
