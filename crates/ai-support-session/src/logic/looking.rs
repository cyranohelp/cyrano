use std::time::Duration;

use crate::logic::activity::{Activity, Retry};
use crate::logic::timing::{HIDING_TIME, MAXIMUM_OUTDATED_ANSWERS};
use crate::logic::{Context, checking, transitions};
use crate::requirement_traits::PendingPoll;
use crate::{GuidanceInLanguage, GuidanceQuery, Pending, QueryReason, RequirementError, Screenshot};

/// Which look this is, which decides what the panel shows meanwhile.
#[derive(Clone, Copy)]
pub(crate) enum Look {
    /// The first look of the AI support session, after the request was heard.
    First,
    /// A look after a step.
    AfterStep,
    /// A look for a request made within the AI support session, after an
    /// indication: a follow-up question, or the suggested action the user
    /// accepted. It takes a new screenshot.
    NewRequest,
}

/// Looks at the screen. A screenshot must never show the desktop app, so the first
/// look uses the one taken as the AI support session started, before the desktop app showed.
/// Any other look captures at once when screenshots leave the desktop app out, and
/// otherwise first hides the desktop app and captures once it is gone.
pub(crate) fn begin(look: Look, context: &mut Context) -> Activity {
    context.record.told_to_wait = false;
    let screenshot_at_start = match look {
        Look::First => context.record.screenshot_at_start.take(),
        Look::AfterStep | Look::NewRequest => None,
    };
    match screenshot_at_start {
        Some(screenshot) => ask(look, screenshot, context),
        None if context.requirements.screen_capturer.shows_desktop_app() => {
            Activity::Hiding { look, until: context.now() + HIDING_TIME }
        }
        None => capture(look, context),
    }
}

pub(crate) fn advance_hiding(look: Look, until: Duration, context: &mut Context) -> Activity {
    if context.now() >= until { capture(look, context) } else { Activity::Hiding { look, until } }
}

/// Takes a screenshot, with the desktop app hidden if screenshots show it, and asks
/// the guidance model.
pub(crate) fn capture(look: Look, context: &mut Context) -> Activity {
    match context.requirements.screen_capturer.capture() {
        Ok(screenshot) => ask(look, screenshot, context),
        Err(error) => transitions::problem(Retry::Looking(look), &error, context),
    }
}

fn ask(look: Look, screenshot: Screenshot, context: &mut Context) -> Activity {
    let reason = match &context.record.next_query_reason {
        Some(next_query_reason) => next_query_reason.clone(),
        None => QueryReason::Request {
            request: context.record.heard_request(),
            additional_instructions: context.additional_instructions.clone(),
        },
    };
    let language = context.spoken_language();
    context.record.screenshot_scale_factor = screenshot.scale_factor;
    context.record.look_asked_at = Some(context.now());
    let guidance_model = &context.requirements.guidance_model;
    let guidance_conversation =
        context.record.guidance_conversation.get_or_insert_with(|| guidance_model.start_conversation());
    Activity::AwaitingGuidance {
        look,
        pending_guidance: guidance_conversation.request_guidance(GuidanceQuery { reason, screenshot, language }),
    }
}

pub(crate) fn advance_awaiting_guidance(
    look: Look,
    pending_guidance: Pending<Result<GuidanceInLanguage, RequirementError>>,
    context: &mut Context,
) -> Activity {
    match pending_guidance.poll() {
        PendingPoll::Waiting => Activity::AwaitingGuidance { look, pending_guidance },
        PendingPoll::Ready(Ok(GuidanceInLanguage { guidance, language, query_tokens: _ })) => {
            context.record.guidance_language = Some(language);
            if answer_outdated(context) {
                // The user typed before seeing the answer: it may point at
                // what is gone, so the AI support session looks again, once
                // the screen has settled, and tells the model why.
                context.record.outdated_answers += 1;
                context.record.next_query_reason = Some(QueryReason::AnswerOutdated);
                return checking::begin(context);
            }
            context.record.outdated_answers = 0;
            transitions::apply_guidance(guidance, context)
        }
        PendingPoll::Ready(Err(error)) => transitions::problem(Retry::Looking(look), &error, context),
        PendingPoll::Lost => transitions::problem(
            Retry::Looking(look),
            &RequirementError::new("the guidance model stopped without an answer"),
            context,
        ),
    }
}

/// Whether the answer about the look's screenshot is out of date: the user
/// pressed a key since its query went out. A screen that the user keeps
/// changing gets an answer after `MAXIMUM_OUTDATED_ANSWERS` looks again,
/// rather than none.
fn answer_outdated(context: &Context) -> bool {
    context.record.outdated_answers < MAXIMUM_OUTDATED_ANSWERS && key_pressed_since_the_look(context)
}

/// Whether the user pressed a key since the query of the last look went out,
/// which the key observer tells where there is one: the screen may then
/// differ from the one that its answer is about. The overlay catches the
/// pointer's buttons and wheel meanwhile, and the panel's buttons change
/// nothing on the screen.
pub(crate) fn key_pressed_since_the_look(context: &Context) -> bool {
    let Some(key_observer) = context.requirements.key_observer.as_ref() else {
        return false;
    };
    let Some(look_asked_at) = context.record.look_asked_at else {
        return false;
    };
    // A failed read takes the answer as it is: the user may well have waited.
    let Ok(Some(since_last_key_press)) = key_observer.since_last_key_press() else {
        return false;
    };
    context.now().saturating_sub(since_last_key_press) > look_asked_at
}
