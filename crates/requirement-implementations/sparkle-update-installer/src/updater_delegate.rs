use std::cell::Cell;

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject};
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_foundation::NSError;

use crate::start_automatic_updates::check_for_updates_now;

thread_local! {
    /// Whether Sparkle checks again once its update cycle ends: the user's
    /// yes dismissed the update that it found, so that it reads the appcast
    /// again.
    static CHECK_WHEN_UPDATE_CYCLE_ENDS: Cell<bool> = const { Cell::new(false) };
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements, and this class does
    // not implement `Drop`.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "CyranoUpdaterDelegate"]
    /// The delegate of Sparkle's updater, an `SPUUpdaterDelegate`, which
    /// starts the check after the user's yes. Sparkle tells it when an
    /// update cycle has ended, once it no longer holds the update, before it
    /// schedules its next check, and lets it start a new one there: any
    /// earlier, as when it tells the user driver to dismiss the update, it
    /// would ignore the check. Sparkle calls it on the main thread, and holds
    /// it weakly.
    struct UpdaterDelegate;

    impl UpdaterDelegate {
        #[unsafe(method(updater:didFinishUpdateCycleForUpdateCheck:error:))]
        fn did_finish_update_cycle(&self, _updater: &AnyObject, _update_check: isize, _error: Option<&NSError>) {
            if CHECK_WHEN_UPDATE_CYCLE_ENDS.replace(false) {
                check_for_updates_now();
            }
        }
    }
);

/// The delegate of Sparkle's updater, which the caller keeps for as long as
/// the updater runs.
pub(crate) fn updater_delegate(main_thread_marker: MainThreadMarker) -> Retained<NSObject> {
    let updater_delegate = UpdaterDelegate::alloc(main_thread_marker).set_ivars(());
    // SAFETY: `init` is NSObject's designated initializer.
    let updater_delegate: Retained<UpdaterDelegate> = unsafe { msg_send![super(updater_delegate), init] };
    Retained::into_super(updater_delegate)
}

/// Has Sparkle check again once its update cycle ends. On the main thread.
pub(crate) fn check_when_update_cycle_ends() {
    CHECK_WHEN_UPDATE_CYCLE_ENDS.set(true);
}
