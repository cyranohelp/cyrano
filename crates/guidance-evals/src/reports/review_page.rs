use std::collections::HashMap;

use serde_json::{Value, json};

use crate::case_result::CaseResult;
use crate::eval_cases::CaseScreenshot;
use crate::eval_cases::Eval;
use crate::eval_cases::EvalCase;
use crate::reports::guidance_json;
use crate::reports::pixel_rect_json;

/// The page that the review data fills in, where its placeholder stands.
const TEMPLATE: &str = include_str!("review_page.html");
const DATA_PLACEHOLDER: &str = "\"REVIEW_DATA\"";

/// The review page of a run, in `results/<run>/`: one slide per turn, with
/// the turn's screenshot, its expected targets, and the guidance's target
/// over it. Without `case_results` it shows the cases' targets alone, to
/// check them before a run.
pub(crate) fn review_page(
    evals: &[Eval],
    screenshots: &HashMap<String, CaseScreenshot>,
    case_results: Option<&[CaseResult]>,
) -> String {
    let screenshots_json: serde_json::Map<String, Value> = screenshots
        .iter()
        .map(|(screenshot_name, case_screenshot)| {
            let targets: serde_json::Map<String, Value> = case_screenshot
                .targets
                .iter()
                .map(|(target_name, target)| (target_name.clone(), pixel_rect_json(*target)))
                .collect();
            let screenshot = &case_screenshot.screenshot;
            (
                screenshot_name.clone(),
                json!({ "width": screenshot.width, "height": screenshot.height, "targets": targets }),
            )
        })
        .collect();
    let cases_json: Vec<Value> = match case_results {
        Some(case_results) => case_results
            .iter()
            .filter_map(|case_result| {
                let eval = evals.iter().find(|eval| eval.name == case_result.eval_name)?;
                let eval_case = eval.cases.iter().find(|eval_case| eval_case.name == case_result.case_name)?;
                Some(case_json(&eval.name, eval_case, Some(case_result)))
            })
            .collect(),
        None => evals
            .iter()
            .flat_map(|eval| eval.cases.iter().map(|eval_case| case_json(&eval.name, eval_case, None)))
            .collect(),
    };
    let review_data = json!({ "screenshots": screenshots_json, "cases": cases_json });
    // A `</script>` inside a string would end the page's script early.
    TEMPLATE.replace(DATA_PLACEHOLDER, &review_data.to_string().replace("</", "<\\/"))
}

/// A case and, after a run, one repetition of it by one model.
fn case_json(eval_name: &str, eval_case: &EvalCase, case_result: Option<&CaseResult>) -> Value {
    let turns: Vec<Value> = eval_case
        .turns
        .iter()
        .enumerate()
        .map(|(turn_index, case_turn)| {
            let turn_result = case_result.and_then(|case_result| case_result.turn_results.get(turn_index));
            json!({
                "screenshot": case_turn.screenshot,
                "after": case_turn.after.map(|turn_outcome| turn_outcome.name()),
                "kinds": case_turn.kinds.iter().map(|kind| kind.name()).collect::<Vec<_>>(),
                "targets": case_turn.targets,
                "other_route_targets": case_turn.other_route_targets,
                "forbidden_targets": case_turn.forbidden_targets,
                "recovery": case_turn.recovery,
                "completes_request": case_turn.completes_request,
                "played": turn_result.is_some(),
                "guidance": turn_result.and_then(|turn_result| turn_result.guidance.as_ref()).map(guidance_json),
                "failure": turn_result.and_then(|turn_result| turn_result.turn_grade.failure.clone()),
                "left_the_route": turn_result.is_some_and(|turn_result| turn_result.turn_grade.left_the_route),
                "latency_seconds": turn_result.map(|turn_result| turn_result.latency.as_secs_f64()),
            })
        })
        .collect();
    json!({
        "model": case_result.map(|case_result| &case_result.model),
        "repetition": case_result.map(|case_result| case_result.repetition),
        "eval": eval_name,
        "case": eval_case.name,
        "language": format!("{:?}", eval_case.language),
        "request": eval_case.request,
        "passed": case_result.map(CaseResult::passed),
        "failure": case_result.and_then(CaseResult::failure),
        "turns": turns,
    })
}
