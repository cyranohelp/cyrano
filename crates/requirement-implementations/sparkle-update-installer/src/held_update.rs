use std::cell::RefCell;

use block2::{Block, RcBlock};
use cyrano_ai_support_session::PublishedState;

use crate::silent_user_driver::settings_window_or_setup_wizard_open;
use crate::update_approval::UPDATE_APPROVAL;
use crate::user_update_choice::UserUpdateChoice;

thread_local! {
    /// The update whose reply Sparkle waits for, on the main thread, where
    /// Sparkle calls the user driver.
    static HELD_UPDATE: RefCell<Option<HeldUpdate>> = const { RefCell::new(None) };
}

/// An update that waits for the user's yes: Sparkle's reply to it, which
/// Sparkle waits for before it checks again, held until the user says yes,
/// however long they leave it for later meanwhile. A release held back in the
/// appcast since installs all the same, as docs/releasing.md says.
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
    /// configuration no longer asks first: it installs by itself, only while
    /// the desktop app is idle, as [`UserUpdateChoice`] says. On the main
    /// thread.
    pub(crate) fn answer() {
        let Some(held_update) = HELD_UPDATE.take() else {
            return;
        };
        UPDATE_APPROVAL.set_waiting(false);
        let phase = held_update.published_state.current().phase;
        let settings_window_or_setup_wizard_open = settings_window_or_setup_wizard_open();
        let user_update_choice = if held_update.ready_to_install {
            UserUpdateChoice::for_ready_update(&phase, settings_window_or_setup_wizard_open)
        } else {
            UserUpdateChoice::for_found_update(false, false, &phase, settings_window_or_setup_wizard_open)
        };
        held_update.reply.call((user_update_choice as isize,));
    }

    /// Drops the held update, whose installation Sparkle gave up: it waits
    /// for its reply no more. On the main thread.
    pub(crate) fn forget() {
        HELD_UPDATE.take();
        UPDATE_APPROVAL.set_waiting(false);
    }
}
