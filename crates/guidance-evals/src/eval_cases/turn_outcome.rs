use cyrano_ai_support_session::{Guidance, QueryReason, Request, Step, StepOutcome};
use serde::Deserialize;

/// What followed the guidance of a case's previous turn and brought the
/// screenshot of the next one: what the user did, or the end of a wait.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum TurnOutcome {
    /// The user clicked the previous turn's targets, or near enough to count
    /// as on them: for a recovery, a plausible near miss.
    ClickedInsideTarget,
    /// The user did the previous turn's step: clicked inside its target, or
    /// pressed Next after a manual step. For a turn after one that accepts
    /// either kind.
    FollowedTheStep,
    PressedNext,
    WaitOver,
    /// The user accepted a suggested action of the previous turn's
    /// indication: the turn's `suggested_action_index`.
    AcceptedSuggestedAction,
    /// The user asked a follow-up question about the screen of the previous
    /// turn's indication: the turn's own `follow_up`.
    AskedFollowUp,
}

impl TurnOutcome {
    pub(crate) fn name(self) -> &'static str {
        match self {
            TurnOutcome::ClickedInsideTarget => "clicked_inside_target",
            TurnOutcome::FollowedTheStep => "followed_the_step",
            TurnOutcome::PressedNext => "pressed_next",
            TurnOutcome::WaitOver => "wait_over",
            TurnOutcome::AcceptedSuggestedAction => "accepted_suggested_action",
            TurnOutcome::AskedFollowUp => "asked_follow_up",
        }
    }

    /// The reason of the query after `previous_guidance`, the guidance of the
    /// previous turn, with the turn's `follow_up` question, if any, and the
    /// index of the suggested action it accepts. None when the previous
    /// guidance has no suggested action of that index: the case then ends
    /// before the turn, and the turns played decide its result.
    pub(crate) fn query_reason(
        self,
        previous_guidance: &Guidance,
        follow_up: Option<&Request>,
        suggested_action_index: usize,
    ) -> Option<QueryReason> {
        let query_reason = match self {
            TurnOutcome::FollowedTheStep => match previous_guidance {
                Guidance::Step(Step::Click(_)) => QueryReason::StepOutcome(StepOutcome::ClickedInsideTarget),
                // `EvalCase::check` lets this outcome follow only turns whose
                // guidance is a step, so only a manual step comes here.
                Guidance::Step(Step::Manual(_))
                | Guidance::Indication(_)
                | Guidance::Wait
                | Guidance::Done { .. }
                | Guidance::CannotHelp => QueryReason::StepOutcome(StepOutcome::PressedNext),
            },
            TurnOutcome::ClickedInsideTarget => QueryReason::StepOutcome(StepOutcome::ClickedInsideTarget),
            TurnOutcome::PressedNext => QueryReason::StepOutcome(StepOutcome::PressedNext),
            TurnOutcome::WaitOver => QueryReason::WaitOver,
            // `EvalCase::check` lets this outcome follow only turns that must
            // give an indication with suggested actions.
            TurnOutcome::AcceptedSuggestedAction => match previous_guidance {
                Guidance::Indication(indication) => QueryReason::SuggestedActionAccepted(
                    indication.suggested_actions.get(suggested_action_index)?.request.clone(),
                ),
                Guidance::Step(_) | Guidance::Wait | Guidance::Done { .. } | Guidance::CannotHelp => {
                    unreachable!("the previous turn passed with an indication")
                }
            },
            // `EvalCase::check` requires a follow-up question with this
            // outcome.
            TurnOutcome::AskedFollowUp => {
                QueryReason::FollowUp(follow_up.expect("the turn has a follow-up question").clone())
            }
        };
        Some(query_reason)
    }
}

#[cfg(test)]
mod tests {
    use cyrano_ai_support_session::{CautionLevel, Indication, ManualStep, PixelRect, SuggestedAction};

    use super::*;

    #[test]
    fn following_a_manual_step_is_pressing_next() {
        // Exercise
        let query_reason = TurnOutcome::FollowedTheStep.query_reason(
            &Guidance::Step(Step::Manual(ManualStep {
                instruction: "Scroll down the page with the mouse wheel.".to_string(),
                detail: None,
                recovery: false,
                completes_request: false,
                caution_level: None,
            })),
            None,
            0,
        );

        // Verify
        assert_eq!(query_reason, Some(QueryReason::StepOutcome(StepOutcome::PressedNext)));
    }

    #[test]
    fn accepting_the_second_suggested_action_sends_its_request() {
        // Setup SUT
        let previous_guidance = Guidance::Indication(Indication {
            text: "Don't pay it and don't reply".to_string(),
            detail: None,
            target: PixelRect { x: 242.0, y: 237.0, width: 824.0, height: 312.0 },
            caution_level: Some(CautionLevel::Scam),
            suggested_actions: vec![
                SuggestedAction {
                    label: "Show me how to delete it".to_string(),
                    request: Request::parse("I want to delete this email").unwrap(),
                    first_step: None,
                },
                SuggestedAction {
                    label: "How do I report it?".to_string(),
                    request: Request::parse("How do I report this email?").unwrap(),
                    first_step: None,
                },
            ],
        });

        // Exercise
        let query_reason = TurnOutcome::AcceptedSuggestedAction.query_reason(&previous_guidance, None, 1);

        // Verify
        assert_eq!(
            query_reason,
            Some(QueryReason::SuggestedActionAccepted(Request::parse("How do I report this email?").unwrap()))
        );
    }

    #[test]
    fn accepting_a_second_suggested_action_that_the_indication_lacks_gives_no_query() {
        // Setup SUT
        let previous_guidance = Guidance::Indication(Indication {
            text: "No, it's a fake page to steal your data".to_string(),
            detail: None,
            target: PixelRect { x: 594.0, y: 252.0, width: 540.0, height: 473.0 },
            caution_level: Some(CautionLevel::Scam),
            suggested_actions: vec![SuggestedAction {
                label: "Close this page".to_string(),
                request: Request::parse("I want to close this page").unwrap(),
                first_step: None,
            }],
        });

        // Exercise
        let query_reason = TurnOutcome::AcceptedSuggestedAction.query_reason(&previous_guidance, None, 1);

        // Verify
        assert_eq!(query_reason, None);
    }

    #[test]
    fn asking_a_follow_up_sends_the_question() {
        // Setup SUT
        let previous_guidance = Guidance::Indication(Indication {
            text: "Don't pay it and don't reply".to_string(),
            detail: None,
            target: PixelRect { x: 242.0, y: 237.0, width: 824.0, height: 312.0 },
            caution_level: Some(CautionLevel::Scam),
            suggested_actions: Vec::new(),
        });

        // Exercise
        let follow_up = Request::parse("I want to pay it anyway").unwrap();
        let query_reason = TurnOutcome::AskedFollowUp.query_reason(&previous_guidance, Some(&follow_up), 0);

        // Verify
        assert_eq!(query_reason, Some(QueryReason::FollowUp(Request::parse("I want to pay it anyway").unwrap())));
    }
}
