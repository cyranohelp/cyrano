//! The transitions that several activities share.

use crate::logic::activity::{Activity, Retry};
use crate::logic::click_step_activity::ClickStepActivity;
use crate::logic::indication::IndicationActivity;
use crate::logic::listening::{self, Listening};
use crate::logic::timing::{MAXIMUM_STEPS, MAXIMUM_WAITS, WAIT_BEFORE_LOOKING_AGAIN};
use crate::logic::{AiSupportSessionRecord, Context, spoken_text};
use crate::{Guidance, ManualStep, Problem, QueryReason, RequirementError, SoundEffect, Step, next_button_label};

/// Starts a new AI support session, in place of the one that runs, if any,
/// which ends. While the desktop app is shown, as `desktop_app_shown` says, a
/// capture that would show it takes no screenshot.
pub(crate) fn start_ai_support_session(desktop_app_shown: bool, context: &mut Context) -> Activity {
    context.record = AiSupportSessionRecord::default();
    // A failed capture leaves none, and so does one for which the system
    // would ask the user first: the first look then captures again, with
    // the desktop app hidden if screenshots show it, and reports the error if it
    // fails once more.
    if !(desktop_app_shown && context.requirements.screen_capturer.shows_desktop_app()) {
        context.record.screenshot_at_start =
            context.requirements.screen_capturer.capture_without_asking().ok().flatten();
    }
    start_listening(context)
}

/// Plays the knocks, which tell the user to speak, and opens the microphone
/// once they have played: at once where they do not play.
pub(crate) fn start_listening(context: &mut Context) -> Activity {
    // Stop speaking, or the microphone would hear the desktop app.
    context.stop_speaking();
    let knocks_duration = context.play_sound_effect(SoundEffect::Knocks).unwrap_or_default();
    listening::open_microphone_when_due(Listening::new(context.now() + knocks_duration), context)
}

/// As [`return_to_idle`], but silences the voice at once.
pub(crate) fn stop_speaking_and_return_to_idle(context: &mut Context) -> Activity {
    context.stop_speaking();
    return_to_idle(context)
}

/// Ends the AI support session, or closes the panel of a remote support
/// session whose activity is dropped, and lets the voice finish what it is
/// saying.
pub(crate) fn return_to_idle(context: &mut Context) -> Activity {
    context.record = AiSupportSessionRecord::default();
    Activity::Idle
}

/// Ends the AI support session whose request the user's step completed, and
/// tells its guidance conversation, which sees no query after that step.
pub(crate) fn complete_request(context: &mut Context) -> Activity {
    if let Some(guidance_conversation) = &mut context.record.guidance_conversation {
        guidance_conversation.note_request_completed();
    }
    return_to_idle(context)
}

pub(crate) fn not_heard(context: &mut Context) -> Activity {
    context.speak(spoken_text::not_heard(context.spoken_language()));
    Activity::NotHeard
}

pub(crate) fn problem(retry: Retry, error: &RequirementError, context: &mut Context) -> Activity {
    eprintln!("cyrano: {error}");
    let problem = match error {
        RequirementError::AllowanceExhausted => Problem::AllowanceExhausted,
        RequirementError::DesktopAppOutdated => Problem::DesktopAppOutdated,
        RequirementError::SignedOut => Problem::SignedOut,
        RequirementError::NoPlan => Problem::NoPlan,
        RequirementError::ConversationExpired => Problem::ConversationExpired,
        RequirementError::ProviderKeyRefused => Problem::ProviderKeyRefused,
        RequirementError::ReasoningLevelRefused => Problem::ReasoningLevelRefused,
        RequirementError::ScreenNotShared => Problem::ScreenNotShared,
        RequirementError::OtherScreenShared => Problem::OtherScreenShared,
        RequirementError::Other(_) => Problem::Other,
    };
    // Only the update ends this problem: it installs without asking.
    if problem == Problem::DesktopAppOutdated
        && let Some(update_installer) = &context.requirements.update_installer
    {
        update_installer.install();
    }
    context.speak(spoken_text::problem(context.spoken_language(), problem));
    Activity::Problem { problem, retry }
}

/// Says that the desktop app cannot help.
pub(crate) fn cannot_help(context: &mut Context) -> Activity {
    context.speak(spoken_text::cannot_help(context.spoken_language()));
    Activity::CannotHelp
}

pub(crate) fn apply_guidance(guidance: Guidance, context: &mut Context) -> Activity {
    match guidance {
        Guidance::Step(step) => {
            context.record.consecutive_waits = 0;
            if context.record.steps_given >= MAXIMUM_STEPS { cannot_help(context) } else { begin_step(step, context) }
        }
        Guidance::Indication(indication) => {
            context.record.consecutive_waits = 0;
            IndicationActivity::begin(indication)
        }
        Guidance::Wait => {
            context.record.consecutive_waits += 1;
            context.record.next_query_reason = Some(QueryReason::WaitOver);
            if context.record.consecutive_waits >= MAXIMUM_WAITS {
                cannot_help(context)
            } else {
                Activity::WaitingToLook { until: context.now() + WAIT_BEFORE_LOOKING_AGAIN }
            }
        }
        Guidance::Done { message, announce } => {
            if !announce {
                return stop_speaking_and_return_to_idle(context);
            }
            context.record.consecutive_waits = 0;
            context.speak(&spoken_text::done(context.spoken_language(), message.as_deref()));
            Activity::Done { message, since: context.now() }
        }
        Guidance::CannotHelp => {
            context.record.consecutive_waits = 0;
            cannot_help(context)
        }
    }
}

/// Shows `step`, with the next number, and says it. A step with a caution
/// is shown at once, as any other: its look and its detail warn, and the
/// click on its target is the user's decision.
pub(crate) fn begin_step(step: Step, context: &mut Context) -> Activity {
    let number = context.record.step_number(&step);
    match step {
        Step::Click(click_step) => {
            let screenshot_scale_factor = context.record.screenshot_scale_factor;
            ClickStepActivity::begin(number, click_step, screenshot_scale_factor, context)
        }
        Step::Manual(manual_step) => {
            speak_manual_step(&manual_step, context);
            Activity::ManualStep { number, step: manual_step }
        }
    }
}

pub(crate) fn speak_manual_step(manual_step: &ManualStep, context: &Context) {
    context.speak(&spoken_text::manual_step(
        context.spoken_language(),
        // The panel shows its button in the desktop app's language.
        next_button_label(context.language),
        &manual_step.instruction,
        manual_step.detail.as_deref(),
        manual_step.caution_level,
    ));
}
