use std::time::Duration;

use crate::{GuidanceConversation, Language, QueryReason, Request, Screenshot, Step, StepOutcome};

/// What the AI support session has learned and done since the AI support session started.
#[derive(Default)]
pub(crate) struct AiSupportSessionRecord {
    pub(crate) request: Option<Request>,
    /// Steps the user has acted on, recovery steps included: the step limit
    /// counts them.
    pub(crate) steps_given: usize,
    /// Steps done, not counting recovery steps nor the steps that they
    /// recovered. The shown step number follows it, so a recovery keeps the
    /// number of the step it recovers.
    completed_forward_steps: u32,
    /// Whether the last step that the user did was not a recovery step: a
    /// recovery step given right after it recovers it.
    last_step_was_forward: bool,
    pub(crate) consecutive_waits: u32,
    /// Taken as the AI support session started, before the desktop app showed anything, for
    /// the first look.
    pub(crate) screenshot_at_start: Option<Screenshot>,
    /// Started with the AI support session's first query, and dropped with the record.
    pub(crate) guidance_conversation: Option<Box<dyn GuidanceConversation>>,
    /// Why the next query is made, from what followed the model's last
    /// answer: a step's outcome, a wait, or, after an indication, a follow-up
    /// question or the accepted suggested action, each a new request in the same
    /// conversation. None until the model first answers: the first query
    /// states the request. It changes only with a new answer's outcome or a
    /// new request, so a retry after a failure sends the same reason again.
    pub(crate) next_query_reason: Option<QueryReason>,
    /// The language the guidance model last wrote in, which the AI support session then
    /// speaks and guides in. None until the model first answers.
    pub(crate) guidance_language: Option<Language>,
    /// Screenshot pixels per display point, of the screenshot that the last
    /// query sent, in whose pixels the guidance gives its targets.
    pub(crate) screenshot_scale_factor: f64,
    /// Whether the user clicked during the current look, and was asked to
    /// wait. Each look starts without.
    pub(crate) told_to_wait: bool,
    /// When the query of the current look went out, by the clock.
    pub(crate) look_asked_at: Option<Duration>,
    /// The answers in a row that the user's input made out of date.
    pub(crate) outdated_answers: u32,
    /// The request of the suggested action that the user accepted, whose
    /// first step, given with it, shows: its outcome tells the model which
    /// action the step was of.
    pub(crate) accepted_suggested_action: Option<Request>,
}

impl AiSupportSessionRecord {
    /// The number that `step`, about to be shown, takes. A recovery step
    /// right after a step that the user did, which led somewhere unintended,
    /// recovers that step, which he does again after it: it no longer counts
    /// as done, and the recovery step takes its number.
    pub(crate) fn step_number(&mut self, step: &Step) -> u32 {
        if step.recovery() && self.last_step_was_forward {
            self.completed_forward_steps -= 1;
            self.last_step_was_forward = false;
        }
        self.completed_forward_steps + 1
    }

    pub(crate) fn record_outcome(&mut self, step: Step, outcome: StepOutcome) {
        self.last_step_was_forward = !step.recovery();
        if self.last_step_was_forward {
            self.completed_forward_steps += 1;
        }
        self.steps_given += 1;
        self.next_query_reason = Some(match self.accepted_suggested_action.take() {
            Some(request) => QueryReason::SuggestedActionStepOutcome { request, outcome },
            None => QueryReason::StepOutcome(outcome),
        });
    }

    pub(crate) fn heard_request(&self) -> Request {
        self.request.clone().expect("the desktop app looks at the screen only after it heard the request")
    }
}
