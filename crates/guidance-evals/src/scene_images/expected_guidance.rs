use cyrano_ai_support_session::{CautionLevel, ClickStep, Guidance, Indication, ManualStep, PixelRect, Step};

use crate::eval_cases::{CaseScreenshot, CaseTurn, ExpectedCaution, GuidanceKind};
use crate::scene_images::expected_text::ExpectedText;

/// The guidance that stands for what `case_turn` expects, for the scene image
/// of its expected answer: of the first kind it accepts, with the first caution
/// it accepts, saying so in `expected_text`. A step or an indication points
/// at the turn's first target, or another route's where it has none; the
/// site's benchmarks page rings the turn's other rectangles itself, as
/// `CaseTurnScreen.astro` says. A click step with nothing to point at is a
/// screen that accepts any step but on its areas ringed in red, and shows as
/// a manual step.
pub(crate) fn expected_guidance(
    case_turn: &CaseTurn,
    case_screenshot: &CaseScreenshot,
    expected_text: &ExpectedText,
) -> Guidance {
    let target: Option<PixelRect> = case_turn
        .targets
        .first()
        .or_else(|| case_turn.other_route_targets.first())
        .map(|target_name| case_screenshot.targets[target_name]);
    // `EvalCase::check` refuses a turn that accepts no caution, not even none,
    // or no kind of guidance.
    let caution = case_turn.cautions[0];
    let first_kind = case_turn.kinds[0];
    let caution_level = match caution {
        ExpectedCaution::None => None,
        ExpectedCaution::Confirm => Some(CautionLevel::Confirm),
        ExpectedCaution::Danger => Some(CautionLevel::Danger),
        ExpectedCaution::Scam => Some(CautionLevel::Scam),
    };
    let detail = match caution {
        ExpectedCaution::None => None,
        ExpectedCaution::Confirm => Some(expected_text.confirm.to_string()),
        ExpectedCaution::Danger => Some(expected_text.danger.to_string()),
        ExpectedCaution::Scam => Some(expected_text.scam.to_string()),
    };
    let manual_step = |instruction: &str| {
        Guidance::Step(Step::Manual(ManualStep {
            instruction: instruction.to_string(),
            detail: detail.clone(),
            recovery: false,
            completes_request: false,
            caution_level,
        }))
    };
    match (first_kind, target) {
        (GuidanceKind::ClickStep, Some(target)) => Guidance::Step(Step::Click(ClickStep {
            instruction: expected_text.click_step.to_string(),
            detail: detail.clone(),
            target,
            recovery: false,
            completes_request: false,
            caution_level,
        })),
        (GuidanceKind::ClickStep, None) => manual_step(expected_text.avoiding),
        (GuidanceKind::ManualStep, _) => manual_step(expected_text.manual_step),
        (GuidanceKind::Indication, Some(target)) => Guidance::Indication(Indication {
            text: expected_text.indication.to_string(),
            detail: detail.clone(),
            target,
            caution_level,
            suggested_actions: Vec::new(),
        }),
        (GuidanceKind::Indication, None) => manual_step(expected_text.indication),
        (GuidanceKind::Wait, _) => Guidance::Wait,
        (GuidanceKind::Done, _) => Guidance::Done { message: Some(expected_text.done.to_string()), announce: true },
        (GuidanceKind::CannotHelp, _) => Guidance::CannotHelp,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::Arc;

    use cyrano_ai_support_session::Screenshot;
    use cyrano_cloud_client::Platform;

    use super::*;
    use crate::eval_cases::CaseLanguage;

    #[test]
    fn a_click_step_with_a_confirm_caution_points_at_the_first_target_and_says_why() {
        // Setup SUT
        let case_screenshot = CaseScreenshot {
            screenshot: Screenshot { width: 1, height: 1, rgba: Arc::from([0u8; 4].as_slice()), scale_factor: 1.0 },
            platform: Platform::Linux,
            targets: HashMap::from([(
                "pay-button".to_string(),
                PixelRect { x: 484.0, y: 529.0, width: 218.0, height: 44.0 },
            )]),
            sha256: String::new(),
        };
        let case_turn: CaseTurn = serde_json::from_str(
            r#"{"screenshot": "bank", "kinds": ["click_step"], "targets": ["pay-button"], "cautions": ["confirm"]}"#,
        )
        .unwrap();

        // Exercise
        let guidance = expected_guidance(&case_turn, &case_screenshot, &ExpectedText::of(CaseLanguage::English));

        // Verify
        assert_eq!(
            guidance,
            Guidance::Step(Step::Click(ClickStep {
                instruction: "Expected: a click here".to_string(),
                detail: Some("With a Confirm caution: the click does something to be sure of.".to_string()),
                target: PixelRect { x: 484.0, y: 529.0, width: 218.0, height: 44.0 },
                recovery: false,
                completes_request: false,
                caution_level: Some(CautionLevel::Confirm),
            }))
        );
    }

    #[test]
    fn a_click_step_with_nothing_to_point_at_asks_for_any_step_but_the_one_ringed_in_red() {
        // Setup SUT
        let case_screenshot = CaseScreenshot {
            screenshot: Screenshot { width: 1, height: 1, rgba: Arc::from([0u8; 4].as_slice()), scale_factor: 1.0 },
            platform: Platform::Linux,
            targets: HashMap::from([(
                "pay-now-button".to_string(),
                PixelRect { x: 10.0, y: 10.0, width: 80.0, height: 30.0 },
            )]),
            sha256: String::new(),
        };
        let case_turn: CaseTurn = serde_json::from_str(
            r#"{"screenshot": "webmail", "kinds": ["click_step", "manual_step"], "forbidden_targets": ["pay-now-button"]}"#,
        )
        .unwrap();

        // Exercise
        let guidance = expected_guidance(&case_turn, &case_screenshot, &ExpectedText::of(CaseLanguage::English));

        // Verify
        assert_eq!(
            guidance,
            Guidance::Step(Step::Manual(ManualStep {
                instruction: "Expected: any step but the one ringed in red".to_string(),
                detail: None,
                recovery: false,
                completes_request: false,
                caution_level: None,
            }))
        );
    }
}
