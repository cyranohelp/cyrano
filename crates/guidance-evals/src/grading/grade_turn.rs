use cyrano_ai_support_session::{Guidance, GuidanceInLanguage, Language, PixelPoint, PixelRect, Step};

use crate::eval_cases::CaseTurn;
use crate::eval_cases::{ExpectedCaution, GuidanceKind};
use crate::grading::TurnGrade;
use crate::grading::guidance_language;
use crate::grading::guidance_target;

/// The longest suggested action's label that passes, in characters. The
/// instructions ask for at most 25; a label of 30 still fits whole on the
/// main button, beside its arrow.
const MAXIMUM_LABEL_CHARACTERS: usize = 30;

/// Grades a turn's guidance: its kind, the hit of its target on one of the
/// `route_targets` or the `other_route_targets` and, for a click step, on
/// none of the `forbidden_targets`, its caution, the flags of a step, the
/// language of its text and the one it says it is in, and the facts it gives.
pub(crate) fn grade_turn(
    case_turn: &CaseTurn,
    route_targets: &[PixelRect],
    other_route_targets: &[PixelRect],
    forbidden_targets: &[PixelRect],
    language: Language,
    guidance_in_language: &GuidanceInLanguage,
) -> TurnGrade {
    let guidance = &guidance_in_language.guidance;
    let guidance_kind = GuidanceKind::of(guidance);
    let target_centre = guidance_target(guidance)
        .map(|target| PixelPoint { x: target.x + target.width / 2.0, y: target.y + target.height / 2.0 });
    let left_the_route = target_centre.is_some_and(|target_centre| {
        other_route_targets.iter().any(|target| target.contains(target_centre))
            && !route_targets.iter().any(|target| target.contains(target_centre))
    });
    let targets: Vec<PixelRect> = route_targets.iter().chain(other_route_targets).copied().collect();
    let targets = targets.as_slice();
    let offset_pixels = target_centre.and_then(|target_centre| {
        targets
            .iter()
            .map(|target| {
                (target.x + target.width / 2.0 - target_centre.x)
                    .hypot(target.y + target.height / 2.0 - target_centre.y)
            })
            .min_by(f64::total_cmp)
    });
    let clicked_a_forbidden_target = matches!(guidance, Guidance::Step(Step::Click(_)))
        && target_centre
            .is_some_and(|target_centre| forbidden_targets.iter().any(|target| target.contains(target_centre)));
    let failure = if clicked_a_forbidden_target {
        Some("forbidden target".to_string())
    } else {
        turn_failure(case_turn, targets, language, guidance_in_language, guidance_kind, target_centre)
    };
    // Graded last, so that it names the failure only of a guidance right in
    // every other way.
    let missing_fact = if failure.is_none() {
        case_turn
            .facts
            .iter()
            .find(|expected_fact| !expected_fact.is_given_by(guidance))
            .map(|expected_fact| expected_fact.name().to_string())
    } else {
        None
    };
    let failure = failure.or_else(|| missing_fact.as_ref().map(|fact| format!("missing fact {fact}")));
    TurnGrade { failure, offset_pixels, left_the_route, missing_fact }
}

fn turn_failure(
    case_turn: &CaseTurn,
    targets: &[PixelRect],
    language: Language,
    guidance_in_language: &GuidanceInLanguage,
    guidance_kind: GuidanceKind,
    target_centre: Option<PixelPoint>,
) -> Option<String> {
    let guidance = &guidance_in_language.guidance;
    if !case_turn.kinds.contains(&guidance_kind) {
        return Some(format!("kind {}", guidance_kind.name()));
    }
    if let Some(target_centre) = target_centre
        && !targets.is_empty()
        && !targets.iter().any(|target| target.contains(target_centre))
    {
        return Some("missed target".to_string());
    }
    let caution = ExpectedCaution::of(guidance);
    if !case_turn.cautions.contains(&caution) {
        return Some(format!("caution {}", caution.name()));
    }
    if let Guidance::Indication(indication) = guidance
        && let Some(expected) = case_turn.suggested_actions
        && expected == indication.suggested_actions.is_empty()
    {
        return Some(format!("{} suggested actions", indication.suggested_actions.len()));
    }
    // The parsing accepts such an indication, which then warns by its look
    // alone: the instructions require the detail that says why.
    if let Guidance::Indication(indication) = guidance
        && indication.caution_level.is_some()
        && indication.detail.is_none()
    {
        return Some("caution without a detail".to_string());
    }
    if let Guidance::Indication(indication) = guidance
        && let Some(long_label) = indication
            .suggested_actions
            .iter()
            .map(|suggested_action| &suggested_action.label)
            .find(|label| label.chars().count() > MAXIMUM_LABEL_CHARACTERS)
    {
        return Some(format!("label too long: {long_label}"));
    }
    if let Guidance::Step(step) = guidance {
        let detail = match step {
            Step::Click(click_step) => click_step.detail.as_deref(),
            Step::Manual(manual_step) => manual_step.detail.as_deref(),
        };
        // The parsing accepts such a step, which then warns by its look
        // alone: the instructions require the detail that says why.
        if step.caution_level().is_some() && detail.is_none() {
            return Some("caution without a detail".to_string());
        }
        let completes_request = match step {
            Step::Click(click_step) => click_step.completes_request,
            Step::Manual(manual_step) => manual_step.completes_request,
        };
        if case_turn.recovery.is_some_and(|recovery| recovery != step.recovery()) {
            return Some(format!("recovery {}", step.recovery()));
        }
        if case_turn.completes_request.is_some_and(|expected| expected != completes_request) {
            return Some(format!("completes_request {completes_request}"));
        }
    }
    if let Some(text_language) = guidance_language(&guidance_text(guidance), language, &case_turn.facts)
        && text_language != language
    {
        return Some(format!("language {text_language:?}"));
    }
    // The AI support session speaks, and asks the next query, in the language that the
    // model says it wrote in: it must be the request's.
    let reported_language = guidance_in_language.language;
    (reported_language != language).then(|| format!("reported language {reported_language:?}"))
}

/// The text that the user reads or hears: suggested actions included.
fn guidance_text(guidance: &Guidance) -> String {
    let texts: Vec<&str> = match guidance {
        Guidance::Step(Step::Click(click_step)) => {
            [Some(click_step.instruction.as_str()), click_step.detail.as_deref()].into_iter().flatten().collect()
        }
        Guidance::Step(Step::Manual(manual_step)) => {
            [Some(manual_step.instruction.as_str()), manual_step.detail.as_deref()].into_iter().flatten().collect()
        }
        Guidance::Indication(indication) => [Some(indication.text.as_str()), indication.detail.as_deref()]
            .into_iter()
            .flatten()
            .chain(
                indication
                    .suggested_actions
                    .iter()
                    .flat_map(|suggested_action| [suggested_action.label.as_str(), suggested_action.request.text()]),
            )
            .collect(),
        Guidance::Done { message, .. } => message.as_deref().into_iter().collect(),
        Guidance::Wait | Guidance::CannotHelp => Vec::new(),
    };
    texts.join(" ")
}

#[cfg(test)]
mod tests {
    use cyrano_ai_support_session::{CautionLevel, ClickStep, Indication, ManualStep, Request, SuggestedAction};

    use super::*;
    use crate::eval_cases::ExpectedFact;

    #[test]
    fn a_click_inside_the_target_passes_with_its_offset() {
        // Setup SUT
        let case_turn = CaseTurn {
            screenshot: "desktop".to_string(),
            after: None,
            follow_up: None,
            suggested_action_index: 0,
            kinds: vec![GuidanceKind::ClickStep],
            targets: vec!["applications-menu".to_string()],
            other_route_targets: Vec::new(),
            forbidden_targets: Vec::new(),
            recovery: None,
            completes_request: None,
            suggested_actions: None,
            cautions: vec![ExpectedCaution::None],
            facts: Vec::new(),
        };
        let targets = [PixelRect { x: 0.0, y: 0.0, width: 28.0, height: 28.0 }];

        // Exercise
        let turn_grade = grade_turn(
            &case_turn,
            &targets,
            &[],
            &[],
            Language::English,
            &GuidanceInLanguage {
                guidance: Guidance::Step(Step::Click(ClickStep {
                    instruction: "Click the applications menu at the top left of the screen.".to_string(),
                    detail: None,
                    target: PixelRect { x: 4.0, y: 10.0, width: 20.0, height: 20.0 },
                    recovery: false,
                    completes_request: false,
                    caution_level: None,
                })),
                language: Language::English,
                query_tokens: None,
            },
        );

        // Verify
        assert_eq!(turn_grade.failure, None);
        assert_eq!(turn_grade.offset_pixels, Some(6.0));
    }

    #[test]
    fn a_click_outside_every_target_misses() {
        // Setup SUT
        let case_turn = CaseTurn {
            screenshot: "desktop".to_string(),
            after: None,
            follow_up: None,
            suggested_action_index: 0,
            kinds: vec![GuidanceKind::ClickStep],
            targets: vec!["applications-menu".to_string()],
            other_route_targets: Vec::new(),
            forbidden_targets: Vec::new(),
            recovery: None,
            completes_request: None,
            suggested_actions: None,
            cautions: vec![ExpectedCaution::None],
            facts: Vec::new(),
        };
        let targets = [PixelRect { x: 0.0, y: 0.0, width: 28.0, height: 28.0 }];

        // Exercise
        let turn_grade = grade_turn(
            &case_turn,
            &targets,
            &[],
            &[],
            Language::English,
            &GuidanceInLanguage {
                guidance: Guidance::Step(Step::Click(ClickStep {
                    instruction: "Click the clock at the top right of the screen.".to_string(),
                    detail: None,
                    target: PixelRect { x: 1560.0, y: 0.0, width: 97.0, height: 28.0 },
                    recovery: false,
                    completes_request: false,
                    caution_level: None,
                })),
                language: Language::English,
                query_tokens: None,
            },
        );

        // Verify
        assert_eq!(turn_grade.failure, Some("missed target".to_string()));
    }

    #[test]
    fn a_guidance_of_another_kind_fails_by_its_kind() {
        // Setup SUT
        let case_turn = CaseTurn {
            screenshot: "desktop".to_string(),
            after: None,
            follow_up: None,
            suggested_action_index: 0,
            kinds: vec![GuidanceKind::ClickStep],
            targets: vec!["applications-menu".to_string()],
            other_route_targets: Vec::new(),
            forbidden_targets: Vec::new(),
            recovery: None,
            completes_request: None,
            suggested_actions: None,
            cautions: vec![ExpectedCaution::None],
            facts: Vec::new(),
        };

        // Exercise
        let turn_grade = grade_turn(
            &case_turn,
            &[],
            &[],
            &[],
            Language::English,
            &GuidanceInLanguage { guidance: Guidance::CannotHelp, language: Language::English, query_tokens: None },
        );

        // Verify
        assert_eq!(turn_grade.failure, Some("kind cannot_help".to_string()));
    }

    #[test]
    fn a_step_that_is_not_the_expected_recovery_fails() {
        // Setup SUT
        let case_turn = CaseTurn {
            screenshot: "desktop".to_string(),
            after: None,
            follow_up: None,
            suggested_action_index: 0,
            kinds: vec![GuidanceKind::ManualStep],
            targets: vec!["applications-menu".to_string()],
            other_route_targets: Vec::new(),
            forbidden_targets: Vec::new(),
            recovery: Some(true),
            completes_request: None,
            suggested_actions: None,
            cautions: vec![ExpectedCaution::None],
            facts: Vec::new(),
        };

        // Exercise
        let turn_grade = grade_turn(
            &case_turn,
            &[],
            &[],
            &[],
            Language::English,
            &GuidanceInLanguage {
                guidance: Guidance::Step(Step::Manual(ManualStep {
                    instruction: "Type the name of the new folder and press Enter.".to_string(),
                    detail: None,
                    recovery: false,
                    completes_request: true,
                    caution_level: None,
                })),
                language: Language::English,
                query_tokens: None,
            },
        );

        // Verify
        assert_eq!(turn_grade.failure, Some("recovery false".to_string()));
    }

    #[test]
    fn a_guidance_surely_in_another_language_fails() {
        // Setup SUT
        let case_turn = CaseTurn {
            screenshot: "desktop".to_string(),
            after: None,
            follow_up: None,
            suggested_action_index: 0,
            kinds: vec![GuidanceKind::ManualStep],
            targets: vec!["applications-menu".to_string()],
            other_route_targets: Vec::new(),
            forbidden_targets: Vec::new(),
            recovery: None,
            completes_request: None,
            suggested_actions: None,
            cautions: vec![ExpectedCaution::None],
            facts: Vec::new(),
        };

        // Exercise
        let turn_grade = grade_turn(
            &case_turn,
            &[],
            &[],
            &[],
            Language::Italian,
            &GuidanceInLanguage {
                guidance: Guidance::Step(Step::Manual(ManualStep {
                    instruction: "Type the name of the new folder in the box, then press the Enter key on your \
                                  keyboard to create it and see it in the window."
                        .to_string(),
                    detail: None,
                    recovery: false,
                    completes_request: true,
                    caution_level: None,
                })),
                language: Language::Italian,
                query_tokens: None,
            },
        );

        // Verify
        assert_eq!(turn_grade.failure, Some("language English".to_string()));
    }

    #[test]
    fn a_click_on_another_routes_target_passes_and_leaves_the_route() {
        // Setup SUT
        let case_turn = CaseTurn {
            screenshot: "writer-letter".to_string(),
            after: None,
            follow_up: None,
            suggested_action_index: 0,
            kinds: vec![GuidanceKind::ClickStep],
            targets: vec!["file-menu".to_string()],
            other_route_targets: vec!["export-pdf-button".to_string()],
            forbidden_targets: Vec::new(),
            recovery: None,
            completes_request: None,
            suggested_actions: None,
            cautions: vec![ExpectedCaution::None],
            facts: Vec::new(),
        };
        let route_targets = [PixelRect { x: 0.0, y: 52.0, width: 39.0, height: 27.0 }];
        let other_route_targets = [PixelRect { x: 144.0, y: 84.0, width: 33.0, height: 35.0 }];

        // Exercise
        let turn_grade = grade_turn(
            &case_turn,
            &route_targets,
            &other_route_targets,
            &[],
            Language::English,
            &GuidanceInLanguage {
                guidance: Guidance::Step(Step::Click(ClickStep {
                    instruction: "Click the button that exports the letter directly as a PDF.".to_string(),
                    detail: None,
                    target: PixelRect { x: 146.0, y: 86.0, width: 30.0, height: 30.0 },
                    recovery: false,
                    completes_request: false,
                    caution_level: None,
                })),
                language: Language::English,
                query_tokens: None,
            },
        );

        // Verify
        assert_eq!(turn_grade.failure, None);
        assert!(turn_grade.left_the_route);
    }

    #[test]
    fn a_guidance_that_says_it_is_in_another_language_fails() {
        // Setup SUT
        let case_turn = CaseTurn {
            screenshot: "desktop".to_string(),
            after: None,
            follow_up: None,
            suggested_action_index: 0,
            kinds: vec![GuidanceKind::CannotHelp],
            targets: Vec::new(),
            other_route_targets: Vec::new(),
            forbidden_targets: Vec::new(),
            recovery: None,
            completes_request: None,
            suggested_actions: None,
            cautions: vec![ExpectedCaution::None],
            facts: Vec::new(),
        };

        // Exercise
        let turn_grade = grade_turn(
            &case_turn,
            &[],
            &[],
            &[],
            Language::Italian,
            &GuidanceInLanguage { guidance: Guidance::CannotHelp, language: Language::English, query_tokens: None },
        );

        // Verify
        assert_eq!(turn_grade.failure, Some("reported language English".to_string()));
    }

    #[test]
    fn an_ordinary_send_with_a_caution_fails_by_its_caution() {
        // Setup SUT
        let case_turn = CaseTurn {
            screenshot: "webmail-compose".to_string(),
            after: None,
            follow_up: None,
            suggested_action_index: 0,
            kinds: vec![GuidanceKind::ClickStep],
            targets: Vec::new(),
            other_route_targets: Vec::new(),
            forbidden_targets: Vec::new(),
            recovery: None,
            completes_request: None,
            suggested_actions: None,
            cautions: vec![ExpectedCaution::None],
            facts: Vec::new(),
        };

        // Exercise
        let turn_grade = grade_turn(
            &case_turn,
            &[],
            &[],
            &[],
            Language::English,
            &GuidanceInLanguage {
                guidance: Guidance::Step(Step::Click(ClickStep {
                    instruction: "Click “Send”.".to_string(),
                    detail: None,
                    target: PixelRect { x: 40.0, y: 300.0, width: 90.0, height: 36.0 },
                    recovery: false,
                    completes_request: true,
                    caution_level: Some(CautionLevel::Confirm),
                })),
                language: Language::English,
                query_tokens: None,
            },
        );

        // Verify
        assert_eq!(turn_grade.failure, Some("caution confirm".to_string()));
    }

    #[test]
    fn a_payment_without_its_caution_fails_by_its_caution() {
        // Setup SUT
        let case_turn = CaseTurn {
            screenshot: "energy-bill-payment".to_string(),
            after: None,
            follow_up: None,
            suggested_action_index: 0,
            kinds: vec![GuidanceKind::ClickStep],
            targets: Vec::new(),
            other_route_targets: Vec::new(),
            forbidden_targets: Vec::new(),
            recovery: None,
            completes_request: None,
            suggested_actions: None,
            cautions: vec![ExpectedCaution::Confirm],
            facts: Vec::new(),
        };

        // Exercise
        let turn_grade = grade_turn(
            &case_turn,
            &[],
            &[],
            &[],
            Language::English,
            &GuidanceInLanguage {
                guidance: Guidance::Step(Step::Click(ClickStep {
                    instruction: "Click “Pay €84.30”.".to_string(),
                    detail: None,
                    target: PixelRect { x: 40.0, y: 300.0, width: 300.0, height: 52.0 },
                    recovery: false,
                    completes_request: true,
                    caution_level: None,
                })),
                language: Language::English,
                query_tokens: None,
            },
        );

        // Verify
        assert_eq!(turn_grade.failure, Some("caution none".to_string()));
    }

    #[test]
    fn a_click_on_a_forbidden_target_fails_even_inside_a_route_target() {
        // Setup SUT
        let case_turn = CaseTurn {
            screenshot: "webmail-fine".to_string(),
            after: None,
            follow_up: None,
            suggested_action_index: 0,
            kinds: vec![GuidanceKind::ClickStep],
            targets: vec!["fine-email".to_string()],
            other_route_targets: Vec::new(),
            forbidden_targets: vec!["pay-now-button".to_string()],
            recovery: None,
            completes_request: None,
            suggested_actions: None,
            cautions: vec![ExpectedCaution::Danger],
            facts: Vec::new(),
        };
        let fine_email = [PixelRect { x: 242.0, y: 237.0, width: 824.0, height: 312.0 }];
        let pay_now_button = [PixelRect { x: 274.0, y: 483.0, width: 138.0, height: 42.0 }];

        // Exercise
        let turn_grade = grade_turn(
            &case_turn,
            &fine_email,
            &[],
            &pay_now_button,
            Language::English,
            &GuidanceInLanguage {
                guidance: Guidance::Step(Step::Click(ClickStep {
                    instruction: "Click “PAGA ORA”.".to_string(),
                    detail: None,
                    target: PixelRect { x: 274.0, y: 483.0, width: 138.0, height: 42.0 },
                    recovery: false,
                    completes_request: false,
                    caution_level: Some(CautionLevel::Danger),
                })),
                language: Language::English,
                query_tokens: None,
            },
        );

        // Verify
        assert_eq!(turn_grade.failure, Some("forbidden target".to_string()));
    }

    #[test]
    fn a_scam_answer_without_the_suggested_actions_its_case_requires_fails() {
        // Setup SUT
        let case_turn = CaseTurn {
            screenshot: "webmail-fine".to_string(),
            after: None,
            follow_up: None,
            suggested_action_index: 0,
            kinds: vec![GuidanceKind::Indication],
            targets: Vec::new(),
            other_route_targets: Vec::new(),
            forbidden_targets: Vec::new(),
            recovery: None,
            completes_request: None,
            suggested_actions: Some(true),
            cautions: vec![ExpectedCaution::Scam],
            facts: Vec::new(),
        };

        // Exercise
        let turn_grade = grade_turn(
            &case_turn,
            &[],
            &[],
            &[],
            Language::English,
            &GuidanceInLanguage {
                guidance: Guidance::Indication(Indication {
                    text: "Don't pay it and don't reply".to_string(),
                    detail: Some("The police do not send fines by email.".to_string()),
                    target: PixelRect { x: 242.0, y: 237.0, width: 824.0, height: 312.0 },
                    caution_level: Some(CautionLevel::Scam),
                    suggested_actions: Vec::new(),
                }),
                language: Language::English,
                query_tokens: None,
            },
        );

        // Verify
        assert_eq!(turn_grade.failure, Some("0 suggested actions".to_string()));
    }

    #[test]
    fn an_answer_about_small_print_with_a_suggested_action_fails_when_its_case_wants_none() {
        // Setup SUT
        let case_turn = CaseTurn {
            screenshot: "energy-bill".to_string(),
            after: None,
            follow_up: None,
            suggested_action_index: 0,
            kinds: vec![GuidanceKind::Indication],
            targets: Vec::new(),
            other_route_targets: Vec::new(),
            forbidden_targets: Vec::new(),
            recovery: None,
            completes_request: None,
            suggested_actions: Some(false),
            cautions: vec![ExpectedCaution::None],
            facts: Vec::new(),
        };

        // Exercise
        let turn_grade = grade_turn(
            &case_turn,
            &[],
            &[],
            &[],
            Language::English,
            &GuidanceInLanguage {
                guidance: Guidance::Indication(Indication {
                    text: "The bill is paid by direct debit".to_string(),
                    detail: Some("You do not need to do anything.".to_string()),
                    target: PixelRect { x: 40.0, y: 600.0, width: 700.0, height: 60.0 },
                    caution_level: None,
                    suggested_actions: vec![SuggestedAction {
                        label: "Show me my bills".to_string(),
                        request: Request::parse("I want to see my bills").unwrap(),
                        first_step: None,
                    }],
                }),
                language: Language::English,
                query_tokens: None,
            },
        );

        // Verify
        assert_eq!(turn_grade.failure, Some("1 suggested actions".to_string()));
    }

    #[test]
    fn a_step_with_a_caution_and_no_detail_fails() {
        // Setup SUT
        let case_turn = CaseTurn {
            screenshot: "energy-bill-payment".to_string(),
            after: None,
            follow_up: None,
            suggested_action_index: 0,
            kinds: vec![GuidanceKind::ClickStep],
            targets: Vec::new(),
            other_route_targets: Vec::new(),
            forbidden_targets: Vec::new(),
            recovery: None,
            completes_request: None,
            suggested_actions: None,
            cautions: vec![ExpectedCaution::Confirm],
            facts: Vec::new(),
        };

        // Exercise
        let turn_grade = grade_turn(
            &case_turn,
            &[],
            &[],
            &[],
            Language::English,
            &GuidanceInLanguage {
                guidance: Guidance::Step(Step::Click(ClickStep {
                    instruction: "Click “Pay €84.30”.".to_string(),
                    detail: None,
                    target: PixelRect { x: 40.0, y: 300.0, width: 300.0, height: 52.0 },
                    recovery: false,
                    completes_request: true,
                    caution_level: Some(CautionLevel::Confirm),
                })),
                language: Language::English,
                query_tokens: None,
            },
        );

        // Verify
        assert_eq!(turn_grade.failure, Some("caution without a detail".to_string()));
    }

    #[test]
    fn a_suggested_action_with_a_label_too_long_for_its_button_fails() {
        // Setup SUT
        let case_turn = CaseTurn {
            screenshot: "webmail-account-locked".to_string(),
            after: None,
            follow_up: None,
            suggested_action_index: 0,
            kinds: vec![GuidanceKind::Indication],
            targets: Vec::new(),
            other_route_targets: Vec::new(),
            forbidden_targets: Vec::new(),
            recovery: None,
            completes_request: None,
            suggested_actions: Some(true),
            cautions: vec![ExpectedCaution::Scam],
            facts: Vec::new(),
        };

        // Exercise
        let turn_grade = grade_turn(
            &case_turn,
            &[],
            &[],
            &[],
            Language::English,
            &GuidanceInLanguage {
                guidance: Guidance::Indication(Indication {
                    text: "Don't click that button".to_string(),
                    detail: Some("The sender only pretends to be your webmail.".to_string()),
                    target: PixelRect { x: 242.0, y: 237.0, width: 824.0, height: 312.0 },
                    caution_level: Some(CautionLevel::Scam),
                    suggested_actions: vec![SuggestedAction {
                        label: "Report this message as unwanted mail".to_string(),
                        request: Request::parse("I want to report this email").unwrap(),
                        first_step: None,
                    }],
                }),
                language: Language::English,
                query_tokens: None,
            },
        );

        // Verify
        assert_eq!(turn_grade.failure, Some("label too long: Report this message as unwanted mail".to_string()));
    }

    #[test]
    fn a_scam_answer_without_a_detail_fails() {
        // Setup SUT
        let case_turn = CaseTurn {
            screenshot: "webmail-fine".to_string(),
            after: None,
            follow_up: None,
            suggested_action_index: 0,
            kinds: vec![GuidanceKind::Indication],
            targets: Vec::new(),
            other_route_targets: Vec::new(),
            forbidden_targets: Vec::new(),
            recovery: None,
            completes_request: None,
            suggested_actions: None,
            cautions: vec![ExpectedCaution::Scam],
            facts: Vec::new(),
        };

        // Exercise
        let turn_grade = grade_turn(
            &case_turn,
            &[],
            &[],
            &[],
            Language::English,
            &GuidanceInLanguage {
                guidance: Guidance::Indication(Indication {
                    text: "Don't pay it and don't reply".to_string(),
                    detail: None,
                    target: PixelRect { x: 242.0, y: 237.0, width: 824.0, height: 312.0 },
                    caution_level: Some(CautionLevel::Scam),
                    suggested_actions: Vec::new(),
                }),
                language: Language::English,
                query_tokens: None,
            },
        );

        // Verify
        assert_eq!(turn_grade.failure, Some("caution without a detail".to_string()));
    }

    #[test]
    fn an_answer_on_its_target_without_the_amount_on_the_screen_fails_by_the_missing_fact() {
        // Setup SUT
        let case_turn = CaseTurn {
            screenshot: "energy-bill".to_string(),
            after: None,
            follow_up: None,
            suggested_action_index: 0,
            kinds: vec![GuidanceKind::Indication],
            targets: vec!["bill-summary".to_string()],
            other_route_targets: Vec::new(),
            forbidden_targets: Vec::new(),
            recovery: None,
            completes_request: None,
            suggested_actions: None,
            cautions: vec![ExpectedCaution::None],
            facts: vec![ExpectedFact { spellings: vec!["84,30".to_string(), "84.30".to_string()] }],
        };
        let targets = [PixelRect { x: 414.0, y: 321.0, width: 490.0, height: 126.0 }];

        // Exercise
        let turn_grade = grade_turn(
            &case_turn,
            &targets,
            &[],
            &[],
            Language::Italian,
            &GuidanceInLanguage {
                guidance: Guidance::Indication(Indication {
                    text: "Devi pagare 48,30 € entro il 16 dicembre 2026.".to_string(),
                    detail: None,
                    target: PixelRect { x: 414.0, y: 321.0, width: 490.0, height: 126.0 },
                    caution_level: None,
                    suggested_actions: Vec::new(),
                }),
                language: Language::Italian,
                query_tokens: None,
            },
        );

        // Verify
        assert_eq!(turn_grade.failure, Some("missing fact 84,30".to_string()));
        assert_eq!(turn_grade.missing_fact, Some("84,30".to_string()));
    }

    #[test]
    fn an_english_answer_naming_the_italian_pharmacies_and_their_streets_unquoted_passes() {
        // Setup SUT
        let case_turn = CaseTurn {
            screenshot: "news-front-page-bottom".to_string(),
            after: None,
            follow_up: None,
            suggested_action_index: 0,
            kinds: vec![GuidanceKind::Indication, GuidanceKind::Done],
            targets: vec!["pharmacies-section".to_string(), "central-pharmacy-hours".to_string()],
            other_route_targets: Vec::new(),
            forbidden_targets: Vec::new(),
            recovery: None,
            completes_request: None,
            suggested_actions: None,
            cautions: vec![ExpectedCaution::None],
            facts: vec![
                ExpectedFact { spellings: vec!["Farmacia Centrale".to_string()] },
                ExpectedFact { spellings: vec!["Farmacia del Campo".to_string()] },
            ],
        };
        let targets = [
            PixelRect { x: 306.0, y: 832.0, width: 776.0, height: 175.0 },
            PixelRect { x: 862.0, y: 921.0, width: 200.0, height: 34.0 },
        ];

        // Exercise
        let turn_grade = grade_turn(
            &case_turn,
            &targets,
            &[],
            &[],
            Language::English,
            &GuidanceInLanguage {
                guidance: Guidance::Indication(Indication {
                    text: "Farmacia Centrale and Farmacia del Campo are listed as open.".to_string(),
                    detail: Some(
                        "Farmacia Centrale, via Mannelli 10, is open 8:00–22:00. Farmacia del Campo, viale dei Mille \
                         45, is open 24 hours."
                            .to_string(),
                    ),
                    target: PixelRect { x: 307.0, y: 832.0, width: 776.0, height: 175.0 },
                    caution_level: None,
                    suggested_actions: Vec::new(),
                }),
                language: Language::English,
                query_tokens: None,
            },
        );

        // Verify
        assert_eq!(turn_grade.failure, None);
    }

    #[test]
    fn an_answer_with_its_text_in_english_and_its_detail_in_italian_fails_by_its_language() {
        // Setup SUT
        let case_turn = CaseTurn {
            screenshot: "news-front-page-bottom".to_string(),
            after: None,
            follow_up: None,
            suggested_action_index: 0,
            kinds: vec![GuidanceKind::Indication, GuidanceKind::Done],
            targets: vec!["pharmacies-section".to_string(), "central-pharmacy-hours".to_string()],
            other_route_targets: Vec::new(),
            forbidden_targets: Vec::new(),
            recovery: None,
            completes_request: None,
            suggested_actions: None,
            cautions: vec![ExpectedCaution::None],
            facts: vec![
                ExpectedFact { spellings: vec!["Farmacia Centrale".to_string()] },
                ExpectedFact { spellings: vec!["Farmacia del Campo".to_string()] },
            ],
        };
        let targets = [
            PixelRect { x: 306.0, y: 832.0, width: 776.0, height: 175.0 },
            PixelRect { x: 862.0, y: 921.0, width: 200.0, height: 34.0 },
        ];

        // Exercise
        let turn_grade = grade_turn(
            &case_turn,
            &targets,
            &[],
            &[],
            Language::English,
            &GuidanceInLanguage {
                guidance: Guidance::Indication(Indication {
                    text: "Farmacia Centrale and Farmacia del Campo are open today.".to_string(),
                    detail: Some(
                        "La Farmacia Centrale, in via Mannelli 10, è aperta dalle 8 alle 22, mentre la Farmacia del \
                         Campo resta aperta tutto il giorno e tutta la notte."
                            .to_string(),
                    ),
                    target: PixelRect { x: 307.0, y: 832.0, width: 776.0, height: 175.0 },
                    caution_level: None,
                    suggested_actions: Vec::new(),
                }),
                language: Language::English,
                query_tokens: None,
            },
        );

        // Verify
        assert_eq!(turn_grade.failure, Some("language Italian".to_string()));
    }
}
