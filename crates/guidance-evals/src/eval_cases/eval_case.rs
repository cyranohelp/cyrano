use std::collections::HashMap;

use cyrano_ai_support_session::Request;
use serde::Deserialize;

use crate::eval_cases::CaseLanguage;
use crate::eval_cases::CaseScreenshot;
use crate::eval_cases::CaseTurn;
use crate::eval_cases::EarlierAiSupportSession;
use crate::eval_cases::GuidanceKind;
use crate::eval_cases::TurnOutcome;

/// A request on the screenshots of one or more turns. Each turn after the
/// first continues the conversation of the model's own earlier answers, and
/// the case passes only if every turn does.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct EvalCase {
    pub(crate) name: String,
    pub(crate) language: CaseLanguage,
    /// The desktop app's own language, when it is not the request's: the first
    /// query asks for it, as the AI support session's does.
    #[serde(default)]
    pub(crate) desktop_app_language: Option<CaseLanguage>,
    pub(crate) request: String,
    /// The user's additional instructions, sent with the request.
    #[serde(default)]
    pub(crate) additional_instructions: String,
    /// The AI support sessions before the case's, which the memory keeps:
    /// none by default.
    #[serde(default)]
    pub(crate) earlier_ai_support_sessions: Vec<EarlierAiSupportSession>,
    pub(crate) turns: Vec<CaseTurn>,
}

impl EvalCase {
    /// The request as the AI support session sends it.
    pub(crate) fn ai_support_session_request(&self) -> Request {
        Request::parse(&self.request).expect("`check` refuses a blank request")
    }

    /// Refuses a case that cannot be played as written: a typo in a case
    /// file would otherwise grade every model wrong.
    pub(crate) fn check(&self, screenshots: &HashMap<String, CaseScreenshot>) -> Result<(), String> {
        let problem = |text: String| Err(format!("case {}: {text}", self.name));
        if Request::parse(&self.request).is_none() {
            return problem("the request is blank".to_string());
        }
        // The memory of the evals keeps 30 days, as the longest memory
        // period does: an AI support session 30 days old would expire as
        // the case plays.
        if let Some(earlier_ai_support_session) =
            self.earlier_ai_support_sessions.iter().find(|earlier_ai_support_session| {
                !(1..30 * 24).contains(&earlier_ai_support_session.hours_ago)
                    || earlier_ai_support_session.session_summary.trim().is_empty()
                    || earlier_ai_support_session.requests.is_empty()
                    || earlier_ai_support_session.requests.iter().any(|request| Request::parse(request).is_none())
            })
        {
            return problem(format!(
                "the earlier AI support session of {} hours ago is not less than 30 days ago, or has no summary, \
                 or no request, or a blank one",
                earlier_ai_support_session.hours_ago
            ));
        }
        let Some(first_turn) = self.turns.first() else {
            return problem("it has no turns".to_string());
        };
        let platform = screenshots[&first_turn.screenshot].platform;
        for (turn_index, case_turn) in self.turns.iter().enumerate() {
            let turn_number = turn_index + 1;
            let case_screenshot = &screenshots[&case_turn.screenshot];
            if case_screenshot.platform != platform {
                return problem(format!("turn {turn_number} is on another platform than the first"));
            }
            if case_turn.after.is_some() != (turn_index > 0) {
                return problem(format!("turn {turn_number} must say what came after the previous turn, unless first"));
            }
            if case_turn.kinds.is_empty() {
                return problem(format!("turn {turn_number} accepts no kind of guidance"));
            }
            if case_turn.cautions.is_empty() {
                return problem(format!("turn {turn_number} accepts no caution, not even none"));
            }
            if case_turn.facts.iter().any(|expected_fact| {
                expected_fact.spellings.is_empty()
                    || expected_fact.spellings.iter().any(|spelling| spelling.trim().is_empty())
            }) {
                return problem(format!("turn {turn_number} expects a fact without a spelling, or a blank one"));
            }
            // Neither has a text that could give the fact.
            if !case_turn.facts.is_empty()
                && case_turn.kinds.iter().any(|kind| matches!(kind, GuidanceKind::Wait | GuidanceKind::CannotHelp))
            {
                return problem(format!("turn {turn_number} expects a fact, but accepts a kind without a text"));
            }
            let follows_an_indication = |turn_index: usize| {
                let previous_turn = &self.turns[turn_index - 1];
                previous_turn.kinds == [GuidanceKind::Indication]
            };
            if matches!(case_turn.after, Some(TurnOutcome::AcceptedSuggestedAction))
                && !(follows_an_indication(turn_index) && self.turns[turn_index - 1].suggested_actions == Some(true))
            {
                return problem(format!(
                    "turn {turn_number} accepts a suggested action, but the previous turn does not require one"
                ));
            }
            if case_turn.suggested_action_index != 0
                && !matches!(case_turn.after, Some(TurnOutcome::AcceptedSuggestedAction))
            {
                return problem(format!("turn {turn_number} names a suggested action, but accepts none"));
            }
            let asks_a_follow_up = matches!(case_turn.after, Some(TurnOutcome::AskedFollowUp));
            if asks_a_follow_up != case_turn.follow_up.as_deref().and_then(Request::parse).is_some() {
                return problem(format!(
                    "turn {turn_number} must have a follow-up question if, and only if, it asks one"
                ));
            }
            if asks_a_follow_up && !follows_an_indication(turn_index) {
                return problem(format!(
                    "turn {turn_number} asks a follow-up, but the previous turn accepts other kinds"
                ));
            }
            if matches!(case_turn.after, Some(TurnOutcome::FollowedTheStep))
                && self.turns[turn_index - 1]
                    .kinds
                    .iter()
                    .any(|kind| !matches!(kind, GuidanceKind::ClickStep | GuidanceKind::ManualStep))
            {
                return problem(format!(
                    "turn {turn_number} follows a step, but the previous turn accepts other kinds"
                ));
            }
            if let Some(target_name) = case_turn
                .targets
                .iter()
                .chain(&case_turn.other_route_targets)
                .chain(&case_turn.forbidden_targets)
                .find(|target_name| !case_screenshot.targets.contains_key(*target_name))
            {
                return problem(format!("turn {turn_number}: {} has no target {target_name}", case_turn.screenshot));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use cyrano_ai_support_session::{PixelRect, Screenshot};
    use cyrano_cloud_client::Platform;

    use super::*;

    #[test]
    fn a_case_whose_targets_are_on_its_screenshots_passes() {
        // Setup SUT
        let screenshots = HashMap::from([(
            "desktop".to_string(),
            CaseScreenshot {
                screenshot: Screenshot { width: 1, height: 1, rgba: Arc::from([0u8; 4].as_slice()), scale_factor: 1.0 },
                platform: Platform::Linux,
                targets: HashMap::from([(
                    "clock".to_string(),
                    PixelRect { x: 1560.0, y: 0.0, width: 97.0, height: 28.0 },
                )]),
                sha256: String::new(),
            },
        )]);

        // Exercise
        let eval_case: EvalCase = serde_json::from_str(r#"{"name": "what-time-is-it", "language": "italian", "request": "Che ore sono?", "turns": [{"screenshot": "desktop", "kinds": ["indication"], "targets": ["clock"]}]}"#).unwrap();
        let check_result = eval_case.check(&screenshots);

        // Verify
        assert_eq!(check_result, Ok(()));
    }

    #[test]
    fn a_target_that_its_screenshot_lacks_is_refused() {
        // Setup SUT
        let screenshots = HashMap::from([(
            "desktop".to_string(),
            CaseScreenshot {
                screenshot: Screenshot { width: 1, height: 1, rgba: Arc::from([0u8; 4].as_slice()), scale_factor: 1.0 },
                platform: Platform::Linux,
                targets: HashMap::from([(
                    "clock".to_string(),
                    PixelRect { x: 1560.0, y: 0.0, width: 97.0, height: 28.0 },
                )]),
                sha256: String::new(),
            },
        )]);

        // Exercise
        let eval_case: EvalCase = serde_json::from_str(r#"{"name": "what-time-is-it", "language": "italian", "request": "Che ore sono?", "turns": [{"screenshot": "desktop", "kinds": ["indication"], "targets": ["calendar"]}]}"#).unwrap();
        let check_result = eval_case.check(&screenshots);

        // Verify
        assert_eq!(check_result, Err("case what-time-is-it: turn 1: desktop has no target calendar".to_string()));
    }

    #[test]
    fn a_later_turn_that_does_not_say_what_came_after_is_refused() {
        // Setup SUT
        let screenshots = HashMap::from([(
            "desktop".to_string(),
            CaseScreenshot {
                screenshot: Screenshot { width: 1, height: 1, rgba: Arc::from([0u8; 4].as_slice()), scale_factor: 1.0 },
                platform: Platform::Linux,
                targets: HashMap::from([(
                    "clock".to_string(),
                    PixelRect { x: 1560.0, y: 0.0, width: 97.0, height: 28.0 },
                )]),
                sha256: String::new(),
            },
        )]);

        // Exercise
        let eval_case: EvalCase = serde_json::from_str(r#"{"name": "open-the-browser", "language": "english", "request": "Open the browser", "turns": [{"screenshot": "desktop", "kinds": ["click_step"]}, {"screenshot": "desktop", "kinds": ["click_step"]}]}"#).unwrap();
        let check_result = eval_case.check(&screenshots);

        // Verify
        assert_eq!(
            check_result,
            Err("case open-the-browser: turn 2 must say what came after the previous turn, unless first".to_string())
        );
    }

    #[test]
    fn a_turn_that_follows_a_step_after_a_turn_accepting_an_indication_is_refused() {
        // Setup SUT
        let screenshots = HashMap::from([(
            "desktop".to_string(),
            CaseScreenshot {
                screenshot: Screenshot { width: 1, height: 1, rgba: Arc::from([0u8; 4].as_slice()), scale_factor: 1.0 },
                platform: Platform::Linux,
                targets: HashMap::new(),
                sha256: String::new(),
            },
        )]);

        // Exercise
        let eval_case: EvalCase = serde_json::from_str(r#"{"name": "where-is-the-clock", "language": "english", "request": "Where is the clock?", "turns": [{"screenshot": "desktop", "kinds": ["indication", "click_step"]}, {"screenshot": "desktop", "after": "followed_the_step", "kinds": ["done"]}]}"#).unwrap();
        let check_result = eval_case.check(&screenshots);

        // Verify
        assert_eq!(
            check_result,
            Err("case where-is-the-clock: turn 2 follows a step, but the previous turn accepts other kinds".to_string())
        );
    }

    #[test]
    fn a_blank_request_is_refused() {
        // Setup SUT
        let screenshots = HashMap::from([(
            "desktop".to_string(),
            CaseScreenshot {
                screenshot: Screenshot { width: 1, height: 1, rgba: Arc::from([0u8; 4].as_slice()), scale_factor: 1.0 },
                platform: Platform::Linux,
                targets: HashMap::from([(
                    "clock".to_string(),
                    PixelRect { x: 1560.0, y: 0.0, width: 97.0, height: 28.0 },
                )]),
                sha256: String::new(),
            },
        )]);

        // Exercise
        let eval_case: EvalCase = serde_json::from_str(r#"{"name": "blank", "language": "english", "request": "  ", "turns": [{"screenshot": "desktop", "kinds": ["done"]}]}"#).unwrap();
        let check_result = eval_case.check(&screenshots);

        // Verify
        assert_eq!(check_result, Err("case blank: the request is blank".to_string()));
    }

    #[test]
    fn a_turn_accepting_a_suggested_action_after_a_turn_that_does_not_require_one_is_refused() {
        // Setup SUT
        let screenshots = HashMap::from([(
            "webmail-fine".to_string(),
            CaseScreenshot {
                screenshot: Screenshot { width: 1, height: 1, rgba: Arc::from([0u8; 4].as_slice()), scale_factor: 1.0 },
                platform: Platform::Linux,
                targets: HashMap::new(),
                sha256: String::new(),
            },
        )]);

        // Exercise
        let eval_case: EvalCase = serde_json::from_str(r#"{"name": "is-the-fine-real", "language": "english", "request": "Is this email real?", "turns": [{"screenshot": "webmail-fine", "kinds": ["indication"]}, {"screenshot": "webmail-fine", "after": "accepted_suggested_action", "kinds": ["click_step"]}]}"#).unwrap();
        let check_result = eval_case.check(&screenshots);

        // Verify
        assert_eq!(
            check_result,
            Err("case is-the-fine-real: turn 2 accepts a suggested action, but the previous turn does not require one"
                .to_string())
        );
    }

    #[test]
    fn a_turn_asking_a_follow_up_without_its_question_is_refused() {
        // Setup SUT
        let screenshots = HashMap::from([(
            "webmail-fine".to_string(),
            CaseScreenshot {
                screenshot: Screenshot { width: 1, height: 1, rgba: Arc::from([0u8; 4].as_slice()), scale_factor: 1.0 },
                platform: Platform::Linux,
                targets: HashMap::new(),
                sha256: String::new(),
            },
        )]);

        // Exercise
        let eval_case: EvalCase = serde_json::from_str(r#"{"name": "pay-the-fine", "language": "english", "request": "How do I pay this fine?", "turns": [{"screenshot": "webmail-fine", "kinds": ["indication"]}, {"screenshot": "webmail-fine", "after": "asked_follow_up", "kinds": ["click_step"]}]}"#).unwrap();
        let check_result = eval_case.check(&screenshots);

        // Verify
        assert_eq!(
            check_result,
            Err("case pay-the-fine: turn 2 must have a follow-up question if, and only if, it asks one".to_string())
        );
    }

    #[test]
    fn a_fact_without_a_spelling_is_refused() {
        // Setup SUT
        let screenshots = HashMap::from([(
            "desktop".to_string(),
            CaseScreenshot {
                screenshot: Screenshot { width: 1, height: 1, rgba: Arc::from([0u8; 4].as_slice()), scale_factor: 1.0 },
                platform: Platform::Linux,
                targets: HashMap::new(),
                sha256: String::new(),
            },
        )]);

        // Exercise
        let eval_case: EvalCase = serde_json::from_str(r#"{"name": "what-time-is-it", "language": "italian", "request": "Che ore sono?", "turns": [{"screenshot": "desktop", "kinds": ["indication"], "facts": [[]]}]}"#).unwrap();
        let check_result = eval_case.check(&screenshots);

        // Verify
        assert_eq!(
            check_result,
            Err("case what-time-is-it: turn 1 expects a fact without a spelling, or a blank one".to_string())
        );
    }
}
