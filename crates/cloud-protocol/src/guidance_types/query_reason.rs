use serde::{Deserialize, Serialize};

use crate::StepOutcome;

/// Why the desktop app asks about a new screenshot, tagged by `"kind"`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum QueryReason {
    /// The first query of an AI support session, which states what the user asked.
    /// `{"kind": "request"}`
    Request,
    /// The user acted on the step of the last answer.
    /// `{"kind": "step_outcome", "outcome": "clicked_inside_target"}`
    StepOutcome { outcome: StepOutcome },
    /// The last answer asked to wait, and the wait is over.
    /// `{"kind": "wait_over"}`
    WaitOver,
    /// After an answer to a question, the user asked something more about
    /// the screen.
    /// `{"kind": "follow_up"}`
    FollowUp,
    /// The user accepted a suggested action of the last answer, whose
    /// request the model guides them through.
    /// `{"kind": "suggested_action_accepted"}`
    SuggestedActionAccepted,
    /// The user pressed a key before the last answer came, which
    /// the model answers again about the new screen.
    /// `{"kind": "answer_outdated"}`
    AnswerOutdated,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_outcome_reason_reads_from_its_tagged_json() {
        // Setup SUT
        let json = r#"{"kind":"step_outcome","outcome":"pressed_next"}"#;

        // Exercise
        let query_reason: QueryReason = serde_json::from_str(json).unwrap();

        // Verify
        assert_eq!(query_reason, QueryReason::StepOutcome { outcome: StepOutcome::PressedNext });
    }
}
