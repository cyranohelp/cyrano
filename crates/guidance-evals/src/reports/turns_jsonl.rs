use serde_json::json;

use crate::case_result::CaseResult;
use crate::reports::guidance_json;

/// Every turn played, one JSON object a line, to look into the failures.
pub(crate) fn turns_jsonl(case_results: &[CaseResult]) -> String {
    let mut lines = String::new();
    for case_result in case_results {
        for (turn_index, turn_result) in case_result.turn_results.iter().enumerate() {
            let line = json!({
                "model": case_result.model,
                "eval": case_result.eval_name,
                "case": case_result.case_name,
                "repetition": case_result.repetition,
                "turn": turn_index + 1,
                "screenshot": turn_result.screenshot,
                "latency_seconds": turn_result.latency.as_secs_f64(),
                "vote_tokens": turn_result.vote_tokens.iter().map(|query_tokens| json!({
                    "input_tokens": query_tokens.input_tokens,
                    "cached_input_tokens": query_tokens.cached_input_tokens,
                    "output_tokens": query_tokens.output_tokens,
                })).collect::<Vec<_>>(),
                "guidance": turn_result.guidance.as_ref().map(guidance_json),
                "session_summary": turn_result.session_summary,
                "failure": turn_result.turn_grade.failure,
                "offset_pixels": turn_result.turn_grade.offset_pixels,
                "left_the_route": turn_result.turn_grade.left_the_route,
            });
            lines.push_str(&format!("{line}\n"));
        }
    }
    lines
}
