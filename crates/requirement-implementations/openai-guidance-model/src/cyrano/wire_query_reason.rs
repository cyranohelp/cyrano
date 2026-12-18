use cyrano_cloud_client::{QueryReason, StepOutcome};

/// The AI support session's reason for a query, as the cloud protocol names it. The
/// query's text tells the model the rest.
pub(crate) fn wire_query_reason(query_reason: &cyrano_ai_support_session::QueryReason) -> QueryReason {
    match query_reason {
        cyrano_ai_support_session::QueryReason::Request { .. } => QueryReason::Request,
        cyrano_ai_support_session::QueryReason::StepOutcome(step_outcome) => {
            QueryReason::StepOutcome { outcome: wire_step_outcome(*step_outcome) }
        }
        cyrano_ai_support_session::QueryReason::WaitOver => QueryReason::WaitOver,
        cyrano_ai_support_session::QueryReason::FollowUp(_) => QueryReason::FollowUp,
        cyrano_ai_support_session::QueryReason::SuggestedActionAccepted(_) => QueryReason::SuggestedActionAccepted,
        cyrano_ai_support_session::QueryReason::AnswerOutdated => QueryReason::AnswerOutdated,
        // Sent as the step outcome that it is.
        cyrano_ai_support_session::QueryReason::SuggestedActionStepOutcome { outcome, .. } => {
            QueryReason::StepOutcome { outcome: wire_step_outcome(*outcome) }
        }
    }
}

fn wire_step_outcome(step_outcome: cyrano_ai_support_session::StepOutcome) -> StepOutcome {
    match step_outcome {
        cyrano_ai_support_session::StepOutcome::ClickedInsideTarget => StepOutcome::ClickedInsideTarget,
        cyrano_ai_support_session::StepOutcome::PressedNext => StepOutcome::PressedNext,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_inside_the_target_is_sent_as_its_outcome() {
        // Exercise
        let wire_reason = wire_query_reason(&cyrano_ai_support_session::QueryReason::StepOutcome(
            cyrano_ai_support_session::StepOutcome::ClickedInsideTarget,
        ));

        // Verify
        assert_eq!(wire_reason, QueryReason::StepOutcome { outcome: StepOutcome::ClickedInsideTarget });
    }
}
