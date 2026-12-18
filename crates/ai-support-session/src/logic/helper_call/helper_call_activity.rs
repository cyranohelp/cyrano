use std::time::Duration;

use super::InterruptedGuidance;
use crate::logic::activity::Activity;
use crate::logic::remote_support_session::RemoteSupportSessionActivity;
use crate::logic::timing::{HELPER_CALL_ANSWER_DELAY, HELPER_CALL_RING_TIME, RINGTONE_INTERVAL};
use crate::logic::{Context, transitions};
use crate::{Helper, HelperCall, SoundEffect};

/// A helper call that rings, with the ringtone, until the user
/// answers or declines it, the helper hangs up, or a minute passes. It
/// never answers by itself, and ignores an answer in its first
/// `HELPER_CALL_ANSWER_DELAY`.
pub(crate) struct HelperCallActivity {
    helper_call: Box<dyn HelperCall>,
    /// The helper who calls, as the desktop app knows them.
    pub(crate) helper: Helper,
    /// The step or the indication of the AI support session that it rings
    /// in place of, if any, which shows again unless the user answers or
    /// presses the shortcut.
    interrupted_guidance: Option<InterruptedGuidance>,
    /// When it started ringing.
    rang_at: Duration,
    rings_until: Duration,
    next_ringtone: Duration,
}

impl HelperCallActivity {
    /// Rings `helper_call` of `helper`, in place of what the panel showed,
    /// which was `interrupted_guidance` if it was a step or an indication,
    /// and tells the helper that it rings.
    pub(crate) fn ring(
        helper_call: Box<dyn HelperCall>,
        helper: Helper,
        interrupted_guidance: Option<InterruptedGuidance>,
        context: &mut Context,
    ) -> Activity {
        context.stop_speaking();
        helper_call.ring();
        let now = context.now();
        let mut helper_call_activity = HelperCallActivity {
            helper_call,
            helper,
            interrupted_guidance,
            rang_at: now,
            rings_until: now + HELPER_CALL_RING_TIME,
            next_ringtone: now,
        };
        helper_call_activity.play_ringtone_when_due(context);
        Activity::HelperCall(helper_call_activity)
    }

    /// Leaves a missed call once the helper hangs up, or once the helper
    /// call has rung its minute, which the helper hears; else rings again
    /// when due.
    pub(crate) fn advance(mut self, context: &mut Context) -> Activity {
        if self.helper_call.hung_up() {
            return leave_missed_call(self.helper, self.interrupted_guidance, self.rang_at, context);
        }
        if context.now() >= self.rings_until {
            let HelperCallActivity { helper_call, helper, interrupted_guidance, rang_at, .. } = self;
            helper_call.report_not_answered();
            return leave_missed_call(helper, interrupted_guidance, rang_at, context);
        }
        self.play_ringtone_when_due(context);
        Activity::HelperCall(self)
    }

    /// Opens the remote support session that answers the helper call, once
    /// it has rung `HELPER_CALL_ANSWER_DELAY`: before, the answer may be a
    /// click meant for the panel that it replaced. The helper takes over from
    /// the AI support session whose step or indication it rang in place of,
    /// which ends as Cancel ends it.
    pub(crate) fn answer(self, context: &mut Context) -> Activity {
        if context.now() < self.rang_at + HELPER_CALL_ANSWER_DELAY {
            return Activity::HelperCall(self);
        }
        if self.interrupted_guidance.is_some() {
            transitions::return_to_idle(context);
        }
        let remote_support_session = self.helper_call.answer();
        RemoteSupportSessionActivity::answer(self.helper, remote_support_session, context)
    }

    /// Declines the helper call, which leaves nothing behind: the step or
    /// the indication that it rang in place of shows again.
    pub(crate) fn decline(self, context: &mut Context) -> Activity {
        self.helper_call.decline();
        match self.interrupted_guidance {
            Some(interrupted_guidance) => interrupted_guidance.resume(context.now() - self.rang_at),
            None => transitions::return_to_idle(context),
        }
    }

    /// Stops ringing as the user turns to something else: the helper hears
    /// that the user is busy, and the missed call shows once the panel is
    /// free.
    pub(crate) fn set_aside(self, context: &mut Context) {
        self.helper_call.refuse_as_busy();
        context.missed_call_helper = Some(self.helper);
    }

    fn play_ringtone_when_due(&mut self, context: &Context) {
        if context.now() >= self.next_ringtone {
            context.play_sound_effect(SoundEffect::Ringtone);
            self.next_ringtone = context.now() + RINGTONE_INTERVAL;
        }
    }
}

/// The missed call of `helper`, whose helper call rang from `rang_at`
/// without an answer. In place of a step or an indication, that shows again,
/// and the missed call once the panel is free.
fn leave_missed_call(
    helper: Helper,
    interrupted_guidance: Option<InterruptedGuidance>,
    rang_at: Duration,
    context: &mut Context,
) -> Activity {
    match interrupted_guidance {
        Some(interrupted_guidance) => {
            context.missed_call_helper = Some(helper);
            interrupted_guidance.resume(context.now() - rang_at)
        }
        None => Activity::MissedCall { helper },
    }
}
