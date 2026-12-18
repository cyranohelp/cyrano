use cyrano_support_protocol::HelperCallId;

/// How far from the desktop app's clock the time that a helper call says it
/// was sent may be, either way, for the helper call to ring: room messages
/// carry no freshness of their own, and a relay server could keep a helper
/// call and send it again. Half a minute allows for the modest skew of two
/// clocks that the systems set from the network; a helper call older than it
/// would also come after the support app gave up waiting, 10 seconds after
/// sending it.
pub(crate) const FRESHNESS_WINDOW_MILLISECONDS: u64 = 30_000;

/// The helper calls of one room that were fresh when they came, which
/// none may come again: so that a relay server that replays a helper call
/// within its freshness window rings nothing. A helper call is forgotten once
/// it would no longer be fresh.
#[derive(Default)]
pub(crate) struct SeenHelperCalls {
    /// Each helper call seen, with when it says it was sent, in milliseconds since
    /// the Unix epoch.
    seen: Vec<(HelperCallId, u64)>,
}

impl SeenHelperCalls {
    /// Whether the helper call of `helper_call_id`, sent at `sent_at` by the
    /// helper's clock, is fresh at `now`, by the desktop app's, both in
    /// milliseconds since the Unix epoch, and seen for the first time: it
    /// then counts as seen.
    pub(crate) fn admit(&mut self, helper_call_id: HelperCallId, sent_at: u64, now: u64) -> bool {
        self.seen.retain(|(_, seen_sent_at)| seen_sent_at.saturating_add(FRESHNESS_WINDOW_MILLISECONDS) >= now);
        if now.abs_diff(sent_at) > FRESHNESS_WINDOW_MILLISECONDS
            || self.seen.iter().any(|(seen_helper_call_id, _)| *seen_helper_call_id == helper_call_id)
        {
            return false;
        }
        self.seen.push((helper_call_id, sent_at));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_helper_call_sent_a_moment_ago_is_admitted() {
        // Setup SUT
        let mut seen_helper_calls = SeenHelperCalls::default();

        // Exercise
        let admitted = seen_helper_calls.admit(HelperCallId::generate(), 1_797_465_600_000, 1_797_465_600_400);

        // Verify
        assert!(admitted);
    }

    #[test]
    fn a_helper_call_sent_by_a_clock_a_little_ahead_is_admitted() {
        // Setup SUT
        let mut seen_helper_calls = SeenHelperCalls::default();

        // Exercise
        let admitted = seen_helper_calls.admit(HelperCallId::generate(), 1_797_465_620_000, 1_797_465_600_000);

        // Verify
        assert!(admitted);
    }

    #[test]
    fn a_helper_call_older_than_the_freshness_window_is_refused() {
        // Setup SUT
        let mut seen_helper_calls = SeenHelperCalls::default();

        // Exercise
        let admitted = seen_helper_calls.admit(HelperCallId::generate(), 1_797_465_600_000, 1_797_465_630_001);

        // Verify
        assert!(!admitted);
    }

    #[test]
    fn a_helper_call_from_further_ahead_than_the_freshness_window_is_refused() {
        // Setup SUT
        let mut seen_helper_calls = SeenHelperCalls::default();

        // Exercise
        let admitted = seen_helper_calls.admit(HelperCallId::generate(), 1_797_465_630_001, 1_797_465_600_000);

        // Verify
        assert!(!admitted);
    }

    #[test]
    fn a_helper_call_seen_before_is_refused() {
        // Setup SUT
        let mut seen_helper_calls = SeenHelperCalls::default();
        let helper_call_id = HelperCallId::generate();
        seen_helper_calls.admit(helper_call_id, 1_797_465_600_000, 1_797_465_600_100);

        // Exercise
        let admitted = seen_helper_calls.admit(helper_call_id, 1_797_465_600_000, 1_797_465_610_000);

        // Verify
        assert!(!admitted);
    }
}
