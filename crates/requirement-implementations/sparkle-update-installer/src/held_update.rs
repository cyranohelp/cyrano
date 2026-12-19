use std::cell::{Cell, RefCell};

use block2::{Block, RcBlock};
use cyrano_ai_support_session::PublishedState;
use dispatch2::DispatchQueue;

use crate::silent_user_driver::settings_window_or_setup_wizard_open;
use crate::start_automatic_updates::check_for_updates_now;
use crate::update_approval::UPDATE_APPROVAL;
use crate::user_update_choice::UserUpdateChoice;

thread_local! {
    /// The update whose reply Sparkle waits for, on the main thread, where
    /// Sparkle calls the user driver.
    static HELD_UPDATE: RefCell<Option<HeldUpdate>> = const { RefCell::new(None) };
    /// Whether Sparkle checks again as soon as it has closed the update
    /// that the user's yes dismissed.
    static CHECK_ONCE_DISMISSED: Cell<bool> = const { Cell::new(false) };
}

/// An update that waits for the user's yes: Sparkle's reply to it, which
/// Sparkle waits for before it checks again, held until the user says yes,
/// however long they leave it for later meanwhile. Sparkle does not read the
/// appcast meanwhile, so the yes to an update only found has it read again:
/// what installs is the release that the appcast names then, not one held
/// back or overtaken since.
pub(crate) struct HeldUpdate {
    reply: RcBlock<dyn Fn(isize)>,
    /// Whether the update is downloaded and ready to install, rather than
    /// only found.
    ready_to_install: bool,
    published_state: PublishedState,
}

impl HeldUpdate {
    /// Holds `reply`, Sparkle's to an update found, or ready to install,
    /// until the user answers, and tells the AI support session that the
    /// update waits. On the main thread.
    pub(crate) fn hold(reply: &Block<dyn Fn(isize)>, ready_to_install: bool, published_state: PublishedState) {
        HELD_UPDATE.set(Some(HeldUpdate { reply: reply.copy(), ready_to_install, published_state }));
        UPDATE_APPROVAL.set_waiting(true);
    }

    /// Answers the held update, if any, once the user said yes or the
    /// configuration no longer asks first. One already downloaded installs,
    /// only while the desktop app is idle, as [`UserUpdateChoice`] says. One
    /// only found is dismissed, with nothing downloaded, and Sparkle checks
    /// again once it has closed it: the update that it finds then downloads
    /// and installs without asking. On the main thread.
    pub(crate) fn answer() {
        let Some(held_update) = HELD_UPDATE.take() else {
            return;
        };
        UPDATE_APPROVAL.set_waiting(false);
        let user_update_choice = if held_update.ready_to_install {
            let phase = held_update.published_state.current().phase;
            UserUpdateChoice::for_ready_update(&phase, settings_window_or_setup_wizard_open())
        } else {
            CHECK_ONCE_DISMISSED.set(true);
            UserUpdateChoice::Dismiss
        };
        held_update.reply.call((user_update_choice as isize,));
    }

    /// Sparkle closed the update that it showed: drops the held update,
    /// whose installation it gave up, and checks again if the user's yes
    /// dismissed it. Sparkle ignores a check while it still holds the
    /// update, so the check waits for the next turn of the main queue; one
    /// that comes too early anyway leaves the update to Sparkle's next hourly
    /// check, which installs it without asking. On the main thread.
    pub(crate) fn dismissed() {
        HELD_UPDATE.take();
        UPDATE_APPROVAL.set_waiting(false);
        if CHECK_ONCE_DISMISSED.replace(false) {
            DispatchQueue::main().exec_async(check_for_updates_now);
        }
    }
}
