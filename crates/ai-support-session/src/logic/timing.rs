//! The AI support session's fixed durations and limits.

use std::time::Duration;

/// The user ends the recording, with the shortcut or the panel's button. One
/// left running stops by itself after this long, and is recognized.
pub(crate) const MAXIMUM_RECORDING: Duration = Duration::from_secs(30);
/// How many microphone levels the listening phase shows.
pub(crate) const LEVEL_HISTORY: usize = 20;

/// A click step's instruction is spoken again after this long without a click,
/// unless the step ends with the next button. The time that a helper call
/// rings in place of the step does not count.
pub(crate) const REPEAT_INSTRUCTION: Duration = Duration::from_secs(25);
/// A click step that watches for the user's click ends the AI support session
/// after this long without one, counted from when it was shown or the user
/// last asked to hear it again: any later click would otherwise capture the
/// screen, maybe long after the user left, and send it to the guidance model.
/// The repeats of the instruction and clicks on the panel do not restart it,
/// and the time that a helper call rings in place of the step does not count.
pub(crate) const CLICK_STEP_TIME_LIMIT: Duration = Duration::from_secs(5 * 60);

/// Polls of the pointer observer that fail for this long mean that the
/// user's clicks cannot be seen: a click step then ends with the next button,
/// as without a pointer observer.
pub(crate) const CLICKS_UNSEEN_AFTER_FAILED_POLLS: Duration = Duration::from_secs(1);

/// The user interface fades the desktop app out within this, before the screen is
/// captured.
pub(crate) const HIDING_TIME: Duration = Duration::from_millis(300);

pub(crate) const SETTLE_INTERVAL: Duration = Duration::from_millis(250);
/// After a step, the screen is captured no sooner than this, nor clicks
/// caught: the step's click may be the first of a double-click, whose second
/// comes within half a second by the systems' default.
pub(crate) const DOUBLE_CLICK_TIME: Duration = Duration::from_millis(500);
pub(crate) const SETTLE_LIMIT: Duration = Duration::from_secs(3);

/// A helper call plays the ringtone this often while it rings.
pub(crate) const RINGTONE_INTERVAL: Duration = Duration::from_secs(4);
/// A helper call rings this long at most, then is missed.
pub(crate) const HELPER_CALL_RING_TIME: Duration = Duration::from_secs(60);
/// A helper call ignores the user's answer this long after it starts
/// ringing: it rings in place of panels whose rightmost pill, Close or
/// Cancel, is on the very spot of its Answer pill, and a click meant to close
/// what the panel showed, or to cancel its step, must not answer it, which
/// would share the screen.
pub(crate) const HELPER_CALL_ANSWER_DELAY: Duration = Duration::from_secs(1);

pub(crate) const WAIT_BEFORE_LOOKING_AGAIN: Duration = Duration::from_secs(2);
/// After this many answers in a row that the user's input made out of date,
/// the next one is taken as it is.
pub(crate) const MAXIMUM_OUTDATED_ANSWERS: u32 = 2;
/// This many wait guidances in a row mean the desktop app cannot help.
pub(crate) const MAXIMUM_WAITS: u32 = 5;
/// An AI support session that has given this many steps cannot give another.
pub(crate) const MAXIMUM_STEPS: usize = 25;

/// An update that the user leaves for later is offered again after this
/// long.
pub(crate) const UPDATE_POSTPONED_FOR: Duration = Duration::from_secs(24 * 60 * 60);

/// The done phase closes by itself after this long, and lets the voice finish.
pub(crate) const DONE_SHOWN_FOR: Duration = Duration::from_secs(2);
/// The end of a remote support session closes by itself after this long, like done.
pub(crate) const REMOTE_SUPPORT_SESSION_ENDED_SHOWN_FOR: Duration = Duration::from_secs(2);
