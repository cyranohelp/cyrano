use std::time::Duration;

use crate::logic::activity::Activity;
use crate::logic::click::Click;
use crate::logic::click_watch::ClickWatch;
use crate::logic::timing::{CLICK_STEP_TIME_LIMIT, REPEAT_INSTRUCTION};
use crate::logic::{Context, checking, spoken_text, transitions};
use crate::{ClickStep, PixelRect, Step, StepOutcome, Voice, next_button_label};

/// How far around a click step's target, in display points, a click still
/// counts as on it: well beyond the ring that the overlay draws around it,
/// since a user who aims at the ring, or at a label beside the target, often
/// lands a little off. A click any farther ends the AI support session, as
/// Cancel does, so a near miss must not.
const NEAR_TARGET_MARGIN: f64 = 40.0;

/// A click step is shown, and the AI support session watches for the user's
/// click, until the time limit ends the AI support session; where it cannot
/// see his clicks, it waits for the next button, as at a manual step. It may
/// stop seeing them during the step, when the pointer observer's polls keep
/// failing: the next button then shows, and the voice says that it ends the
/// step once it has finished what it was saying. After
/// a click on or near the target, or the next button, the AI support session
/// looks again, unless the step completes the request and the click was on
/// the target itself; a click elsewhere ends it, as Cancel does. A step with a caution is shown as any other: the
/// click on its target is the user's decision.
pub(crate) struct ClickStepActivity {
    pub(crate) number: u32,
    pub(crate) step: ClickStep,
    /// Whether the step ends when the user presses the next button, since
    /// the AI support session has no pointer observer to see his click, or
    /// its polls have failed for a while. Once shown, the button stays until
    /// the step ends, and a click that the pointer observer sees again still
    /// ends it. A known limit of this fallback: a click on the panel closes a menu that
    /// the user's click opened in the application beneath, so at a step that
    /// opens a menu the next button closes it before the next look, and the
    /// guidance model may give the same step again.
    pub(crate) ends_with_next_button: bool,
    /// Whether the hint that the next button now ends the step waits for the
    /// voice to finish what it is saying.
    next_hint_pending: bool,
    /// The target and the margin around it, where a click does the step.
    near_target_area: PixelRect,
    last_spoken_at: Duration,
    /// When the step was shown, or the user last asked to hear it again,
    /// from which [`CLICK_STEP_TIME_LIMIT`] counts.
    time_limit_started_at: Duration,
    click_watch: ClickWatch,
}

impl ClickStepActivity {
    /// Shows `step` and says it. `screenshot_scale_factor` is that of the
    /// screenshot whose pixels the step's target is in.
    pub(crate) fn begin(number: u32, step: ClickStep, screenshot_scale_factor: f64, context: &mut Context) -> Activity {
        let near_target_area = step.target.expand(NEAR_TARGET_MARGIN * screenshot_scale_factor);
        let now = context.now();
        let click_step_activity = ClickStepActivity {
            number,
            step,
            ends_with_next_button: context.requirements.pointer_observer.is_none(),
            next_hint_pending: false,
            near_target_area,
            last_spoken_at: now,
            time_limit_started_at: now,
            click_watch: ClickWatch::default(),
        };
        click_step_activity.speak(context);
        Activity::ClickStep(click_step_activity)
    }

    pub(crate) fn advance(mut self, context: &mut Context) -> Activity {
        // A step that ends with the next button has no time limit, since it
        // captures nothing until the user presses the button. Nor is it
        // repeated by itself, as a manual step is not: the user has usually
        // clicked already, and hearing the step again would ask him to click
        // once more.
        if !self.ends_with_next_button {
            // Silently, as at a cancel: the user is likely gone.
            if (context.now() - self.time_limit_started_at) >= CLICK_STEP_TIME_LIMIT {
                return transitions::stop_speaking_and_return_to_idle(context);
            }
            if (context.now() - self.last_spoken_at) >= REPEAT_INSTRUCTION {
                return self.speak_again(context);
            }
        }
        if let Some(click) = self.click_watch.click_outside_panel(context) {
            return after_click(self.step, self.near_target_area, click, context);
        }
        if !self.ends_with_next_button && self.click_watch.sees_no_clicks(context.now()) {
            self.ends_with_next_button = true;
            self.next_hint_pending = true;
        }
        // Said alone, after the instruction rather than over it.
        if self.next_hint_pending && context.voice() != Voice::Speaking {
            self.next_hint_pending = false;
            context.speak(&spoken_text::click_step_next_hint(
                context.spoken_language(),
                next_button_label(context.language),
            ));
        }
        Activity::ClickStep(self)
    }

    /// Shows the step again after a helper call rang in its place for
    /// `stood_still_for`, which counts neither towards the time limit nor
    /// towards the next repeat. Its clicks are watched anew: a press made
    /// before it rang, or while it rang, is not taken for the step's click.
    pub(crate) fn resume(mut self, stood_still_for: Duration) -> Activity {
        self.time_limit_started_at += stood_still_for;
        self.last_spoken_at += stood_still_for;
        self.click_watch = ClickWatch::default();
        Activity::ClickStep(self)
    }

    /// The user asked to hear the step again: he is there, so the time limit
    /// counts anew.
    pub(crate) fn repeat(mut self, context: &mut Context) -> Activity {
        self.time_limit_started_at = context.now();
        self.speak_again(context)
    }

    fn speak_again(mut self, context: &mut Context) -> Activity {
        // The step said again carries the hint, where it ends with the next
        // button.
        self.next_hint_pending = false;
        self.speak(context);
        self.last_spoken_at = context.now();
        Activity::ClickStep(self)
    }

    /// The user has done the step, where the AI support session cannot see
    /// his click: it then follows as at a manual step. Where it sees his
    /// clicks the panel shows no next button, and nothing changes.
    pub(crate) fn press_next(self, context: &mut Context) -> Activity {
        if !self.ends_with_next_button {
            return Activity::ClickStep(self);
        }
        let completes_request = self.step.completes_request;
        context.record.record_outcome(Step::Click(self.step), StepOutcome::PressedNext);
        // The step is done: the hint to press the button is said no more.
        context.stop_speaking();
        if completes_request { transitions::complete_request(context) } else { checking::begin(context) }
    }

    /// Says the step; where it ends with the next button, then how to say
    /// that it is done.
    fn speak(&self, context: &Context) {
        let step = &self.step;
        let spoken_step = if self.ends_with_next_button {
            spoken_text::click_step_ending_with_next_button(
                context.spoken_language(),
                // The panel shows its button in the desktop app's language.
                next_button_label(context.language),
                &step.instruction,
                step.detail.as_deref(),
                step.caution_level,
            )
        } else {
            spoken_text::step(context.spoken_language(), &step.instruction, step.detail.as_deref(), step.caution_level)
        };
        context.speak(&spoken_step);
    }
}

/// What follows the user's `click`, outside the panel, on the screen where
/// `step` was shown. Pressed in `near_target_area`, it did the step: the AI
/// support session looks again, unless the step completes the request, the
/// primary button made the click, and it was pressed on the target itself.
/// Pressed elsewhere, the user has turned to something else, as a click on
/// the dimmed screen around the target says: the AI support session ends, as
/// Cancel ends it, without looking again.
fn after_click(step: ClickStep, near_target_area: PixelRect, click: Click, context: &mut Context) -> Activity {
    if !near_target_area.contains(click.press_position) {
        return transitions::stop_speaking_and_return_to_idle(context);
    }
    let ends_the_request =
        step.completes_request && click.by_primary_button && step.target.contains(click.press_position);
    context.record.record_outcome(Step::Click(step), StepOutcome::ClickedInsideTarget);
    // The model looks again to see what the click did: one of another
    // button opened a context menu, say, rather than sending or saving; one
    // beside the target may have hit a button next to it, such as Cancel
    // beside OK, which the user must not take for the request done.
    if ends_the_request {
        context.stop_speaking();
        return transitions::complete_request(context);
    }
    checking::begin(context)
}
