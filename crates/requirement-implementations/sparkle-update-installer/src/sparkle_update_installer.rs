use cyrano_ai_support_session::UpdateInstaller;
use dispatch2::DispatchQueue;

use crate::held_update::HeldUpdate;
use crate::update_approval::UPDATE_APPROVAL;

/// The update installer of Sparkle's updater, which
/// [`start_automatic_updates`](crate::start_automatic_updates) starts once
/// for the process: the update that waits for the user's yes, when the
/// configuration asks first. Sparkle's user driver answers on the main
/// thread.
pub struct SparkleUpdateInstaller;

impl SparkleUpdateInstaller {
    /// The update installer, which makes each update wait for the user's
    /// yes when `asks_first`, and otherwise install by itself while the
    /// desktop app is idle, from now on: the configuration that each AI
    /// support session is built with decides. An update that waits when the
    /// configuration stops asking first installs by itself.
    pub fn new(asks_first: bool) -> SparkleUpdateInstaller {
        UPDATE_APPROVAL.set_asks_first(asks_first);
        if !asks_first {
            DispatchQueue::main().exec_async(HeldUpdate::answer);
        }
        SparkleUpdateInstaller
    }
}

impl UpdateInstaller for SparkleUpdateInstaller {
    fn has_waiting_update(&self) -> bool {
        UPDATE_APPROVAL.waiting()
    }

    fn install(&self) {
        UPDATE_APPROVAL.approve();
        // At once, and not only once the main thread answers: the idle AI
        // support session would otherwise offer the update again meanwhile.
        UPDATE_APPROVAL.set_waiting(false);
        DispatchQueue::main().exec_async(HeldUpdate::answer);
    }
}
