use std::time::Duration;

use crate::logic::Context;
use crate::logic::activity::Activity;
use crate::logic::looking::{self, Look};
use crate::logic::screen_thumbnail::ScreenThumbnail;
use crate::logic::timing::{DOUBLE_CLICK_TIME, HIDING_TIME, SETTLE_INTERVAL, SETTLE_LIMIT};

/// The AI support session waits for the screen to settle after a step, with the desktop app
/// hidden if screenshots show it.
pub(crate) struct Settling {
    started_at: Duration,
    next_capture_at: Duration,
    previous_thumbnail: Option<ScreenThumbnail>,
}

pub(crate) fn begin(context: &mut Context) -> Activity {
    context.record.told_to_wait = false;
    let now = context.now();
    let hiding_time =
        if context.requirements.screen_capturer.shows_desktop_app() { HIDING_TIME } else { Duration::ZERO };
    let first_capture_at = now + hiding_time.max(DOUBLE_CLICK_TIME);
    Activity::Settling(Settling { started_at: now, next_capture_at: first_capture_at, previous_thumbnail: None })
}

pub(crate) fn advance_settling(mut settling: Settling, context: &mut Context) -> Activity {
    let now = context.now();
    if (now - settling.started_at) >= SETTLE_LIMIT {
        return looking::capture(Look::AfterStep, context);
    }
    if now < settling.next_capture_at {
        return Activity::Settling(settling);
    }
    // A failed capture ends the wait: the look's own capture reports it.
    let Ok(screenshot) = context.requirements.screen_capturer.capture() else {
        return looking::capture(Look::AfterStep, context);
    };
    let thumbnail = ScreenThumbnail::of(&screenshot);
    if settling
        .previous_thumbnail
        .as_ref()
        .is_some_and(|previous_thumbnail| previous_thumbnail.nearly_identical(&thumbnail))
    {
        return looking::capture(Look::AfterStep, context);
    }
    settling.previous_thumbnail = Some(thumbnail);
    settling.next_capture_at = now + SETTLE_INTERVAL;
    Activity::Settling(settling)
}

pub(crate) fn advance_waiting_to_look(until: Duration, context: &mut Context) -> Activity {
    if context.now() >= until { looking::begin(Look::AfterStep, context) } else { Activity::WaitingToLook { until } }
}
