use std::sync::atomic::{AtomicBool, Ordering};

/// What Sparkle's user driver, on the main thread, and the AI support
/// session's update installer, on its own thread, share, for as long as the
/// desktop app runs: one updater per process, whatever configuration each
/// AI support session is built with.
pub(crate) struct UpdateApproval {
    /// Whether the configuration asks that each update wait for the user's
    /// yes.
    asks_first: AtomicBool,
    /// Whether a newer release waits for that yes: Sparkle's reply is held
    /// until the user answers.
    waiting: AtomicBool,
    /// Whether the user said yes, or the server refused this desktop app,
    /// which holds for every later update until the desktop app ends: the
    /// new one asks again.
    approved: AtomicBool,
}

pub(crate) static UPDATE_APPROVAL: UpdateApproval = UpdateApproval {
    asks_first: AtomicBool::new(false),
    waiting: AtomicBool::new(false),
    approved: AtomicBool::new(false),
};

impl UpdateApproval {
    pub(crate) fn asks_first(&self) -> bool {
        self.asks_first.load(Ordering::SeqCst)
    }

    pub(crate) fn set_asks_first(&self, asks_first: bool) {
        self.asks_first.store(asks_first, Ordering::SeqCst);
    }

    pub(crate) fn waiting(&self) -> bool {
        self.waiting.load(Ordering::SeqCst)
    }

    pub(crate) fn set_waiting(&self, waiting: bool) {
        self.waiting.store(waiting, Ordering::SeqCst);
    }

    pub(crate) fn approved(&self) -> bool {
        self.approved.load(Ordering::SeqCst)
    }

    pub(crate) fn approve(&self) {
        self.approved.store(true, Ordering::SeqCst);
    }
}
