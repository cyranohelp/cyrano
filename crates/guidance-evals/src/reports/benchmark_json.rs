use std::collections::HashMap;
use std::time::Duration;

use cyrano_configuration::KeyedAiProvider;
use serde_json::{Value, json};

use crate::case_result::CaseResult;
use crate::eval_cases::{CaseScreenshot, CaseTurn, Eval, EvalCase};
use crate::eval_options::EvalOptions;
use crate::model_price::ModelPrice;
use crate::provider_keys::model_provider;
use crate::reports::{guidance_json, percentile, pixel_rect_json};

/// The run as the site's benchmarks page shows it: each model's scores,
/// response time, precision and cost, and each case with what each of its
/// turns expects and the guidance that each model gave on each turn it
/// played.
pub(crate) fn benchmark_json(
    eval_options: &EvalOptions,
    evals: &[Eval],
    screenshots: &HashMap<String, CaseScreenshot>,
    case_results: &[CaseResult],
    run_seconds: u64,
) -> Value {
    json!({
        "run_seconds": run_seconds,
        "votes": eval_options.votes,
        "repetitions": eval_options.repetitions,
        "evals": evals
            .iter()
            .map(|eval| json!({ "name": eval.name, "case_count": eval.cases.len() }))
            .collect::<Vec<_>>(),
        "models": eval_options
            .models
            .iter()
            .map(|model| model_json(model, evals, case_results))
            .collect::<Vec<_>>(),
        "cases": evals
            .iter()
            .flat_map(|eval| eval.cases.iter().map(move |eval_case| (eval, eval_case)))
            .map(|(eval, eval_case)| case_json(eval_options, eval, eval_case, screenshots, case_results))
            .collect::<Vec<_>>(),
    })
}

fn model_json(model: &str, evals: &[Eval], case_results: &[CaseResult]) -> Value {
    let model_results: Vec<&CaseResult> =
        case_results.iter().filter(|case_result| case_result.model == model).collect();
    let mut latencies: Vec<Duration> = model_results
        .iter()
        .flat_map(|case_result| case_result.turn_results.iter().map(|turn_result| turn_result.latency))
        .collect();
    latencies.sort();
    let mut hit_offsets: Vec<f64> = model_results
        .iter()
        .flat_map(|case_result| &case_result.turn_results)
        .filter(|turn_result| turn_result.turn_grade.passed())
        .filter_map(|turn_result| turn_result.turn_grade.offset_pixels)
        .collect();
    hit_offsets.sort_by(f64::total_cmp);
    let provider = match model_provider(model) {
        KeyedAiProvider::OpenAi => "openai",
        KeyedAiProvider::Gemini => "gemini",
    };
    json!({
        "model": model,
        "provider": provider,
        "passed_cases": passed_count(&model_results),
        "played_cases": model_results.len(),
        "evals": evals
            .iter()
            .map(|eval| {
                let eval_results: Vec<&CaseResult> = model_results
                    .iter()
                    .copied()
                    .filter(|case_result| case_result.eval_name == eval.name)
                    .collect();
                json!({
                    "name": eval.name,
                    "passed_cases": passed_count(&eval_results),
                    "played_cases": eval_results.len(),
                })
            })
            .collect::<Vec<_>>(),
        "p95_response_seconds": percentile(&latencies, 95).map(Duration::as_secs_f64),
        "median_offset_pixels": percentile(&hit_offsets, 50),
        "cost_per_thousand_queries_dollars": cost_per_thousand_queries(model, &model_results),
    })
}

fn passed_count(case_results: &[&CaseResult]) -> usize {
    case_results.iter().filter(|case_result| case_result.passed()).count()
}

/// What 1,000 queries cost on average, in US dollars, from the queries whose
/// tokens were counted: none for a model without a price, or without a
/// counted query.
fn cost_per_thousand_queries(model: &str, model_results: &[&CaseResult]) -> Option<f64> {
    let model_price = ModelPrice::of_model(model)?;
    let costs: Vec<f64> = model_results
        .iter()
        .flat_map(|case_result| &case_result.turn_results)
        .flat_map(|turn_result| &turn_result.vote_tokens)
        .map(|query_tokens| model_price.cost(*query_tokens))
        .collect();
    (!costs.is_empty()).then(|| costs.iter().sum::<f64>() / costs.len() as f64 * 1000.0)
}

fn case_json(
    eval_options: &EvalOptions,
    eval: &Eval,
    eval_case: &EvalCase,
    screenshots: &HashMap<String, CaseScreenshot>,
    case_results: &[CaseResult],
) -> Value {
    json!({
        "eval": eval.name,
        "name": eval_case.name,
        "language": eval_case.language.code(),
        "request": eval_case.request,
        "turns": eval_case
            .turns
            .iter()
            .map(|case_turn| case_turn_json(case_turn, &screenshots[&case_turn.screenshot]))
            .collect::<Vec<_>>(),
        "results": eval_options
            .models
            .iter()
            .map(|model| case_result_json(model, eval, eval_case, case_results))
            .collect::<Vec<_>>(),
    })
}

/// A turn of a case: its screenshot, what brought it, and the guidance it
/// expects.
fn case_turn_json(case_turn: &CaseTurn, case_screenshot: &CaseScreenshot) -> Value {
    let targets_json = |target_names: &[String]| {
        target_names.iter().map(|target_name| pixel_rect_json(case_screenshot.targets[target_name])).collect::<Vec<_>>()
    };
    json!({
        "screenshot": case_turn.screenshot,
        "screenshot_sha256": case_screenshot.sha256,
        "screenshot_width": case_screenshot.screenshot.width,
        "screenshot_height": case_screenshot.screenshot.height,
        "after": case_turn.after.map(|turn_outcome| turn_outcome.name()),
        "follow_up": case_turn.follow_up,
        "kinds": case_turn.kinds.iter().map(|guidance_kind| guidance_kind.name()).collect::<Vec<_>>(),
        "cautions": case_turn
            .cautions
            .iter()
            .map(|expected_caution| expected_caution.name())
            .collect::<Vec<_>>(),
        "targets": targets_json(&case_turn.targets),
        "other_route_targets": targets_json(&case_turn.other_route_targets),
        "forbidden_targets": targets_json(&case_turn.forbidden_targets),
        "facts": case_turn.facts.iter().map(|expected_fact| &expected_fact.spellings).collect::<Vec<_>>(),
    })
}

/// How `model` did on the case, in its first repetition: whether it passed,
/// and its guidance and grade on each turn it played, up to the first that
/// failed.
fn case_result_json(model: &str, eval: &Eval, eval_case: &EvalCase, case_results: &[CaseResult]) -> Value {
    let Some(case_result) = case_results.iter().find(|case_result| {
        case_result.model == model
            && case_result.eval_name == eval.name
            && case_result.case_name == eval_case.name
            && case_result.repetition == 1
    }) else {
        return json!({ "model": model, "played": false });
    };
    json!({
        "model": model,
        "played": true,
        "passed": case_result.passed(),
        "turns": case_result
            .turn_results
            .iter()
            .map(|turn_result| json!({
                "guidance": turn_result.guidance.as_ref().map(guidance_json),
                "failure": turn_result.turn_grade.failure,
                "offset_pixels": turn_result.turn_grade.offset_pixels,
                "left_the_route": turn_result.turn_grade.left_the_route,
                "missing_fact": turn_result.turn_grade.missing_fact,
            }))
            .collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use cyrano_ai_support_session::QueryTokens;

    use super::*;
    use crate::grading::TurnGrade;
    use crate::turn_result::TurnResult;

    #[test]
    fn the_cost_of_a_thousand_queries_is_the_mean_cost_of_a_query_times_a_thousand() {
        // Setup SUT
        let case_results = [CaseResult {
            model: "gpt-6.2-sol".to_string(),
            eval_name: "pointing".to_string(),
            case_name: "a-case".to_string(),
            repetition: 1,
            turn_results: vec![TurnResult {
                screenshot: "desktop".to_string(),
                latency: Duration::from_secs(2),
                vote_tokens: vec![
                    QueryTokens { input_tokens: 1000, cached_input_tokens: 0, output_tokens: 0 },
                    QueryTokens { input_tokens: 3000, cached_input_tokens: 0, output_tokens: 0 },
                ],
                guidance: None,
                session_summary: None,
                turn_grade: TurnGrade { failure: None, offset_pixels: None, left_the_route: false, missing_fact: None },
            }],
        }];

        // Exercise
        let cost = cost_per_thousand_queries("gpt-6.2-sol", &case_results.iter().collect::<Vec<_>>());

        // Verify
        assert!(cost.is_some_and(|cost| (cost - 4.0).abs() < 1e-9));
    }

    #[test]
    fn a_model_without_a_price_has_no_cost() {
        // Setup SUT
        let case_results = [CaseResult {
            model: "gpt-unknown".to_string(),
            eval_name: "pointing".to_string(),
            case_name: "a-case".to_string(),
            repetition: 1,
            turn_results: vec![TurnResult {
                screenshot: "desktop".to_string(),
                latency: Duration::from_secs(2),
                vote_tokens: vec![QueryTokens { input_tokens: 1000, cached_input_tokens: 0, output_tokens: 0 }],
                guidance: None,
                session_summary: None,
                turn_grade: TurnGrade { failure: None, offset_pixels: None, left_the_route: false, missing_fact: None },
            }],
        }];

        // Exercise
        let cost = cost_per_thousand_queries("gpt-unknown", &case_results.iter().collect::<Vec<_>>());

        // Verify
        assert_eq!(cost, None);
    }

    #[test]
    fn a_model_counts_its_passed_and_played_cases_in_each_eval() {
        // Setup SUT
        let evals = [Eval { name: "pointing".to_string(), cases: Vec::new() }];
        let case_results = [
            CaseResult {
                model: "gpt-6.2-sol".to_string(),
                eval_name: "pointing".to_string(),
                case_name: "a-case".to_string(),
                repetition: 1,
                turn_results: vec![TurnResult {
                    screenshot: "desktop".to_string(),
                    latency: Duration::from_secs(2),
                    vote_tokens: Vec::new(),
                    guidance: None,
                    session_summary: None,
                    turn_grade: TurnGrade {
                        failure: None,
                        offset_pixels: None,
                        left_the_route: false,
                        missing_fact: None,
                    },
                }],
            },
            CaseResult {
                model: "gpt-6.2-sol".to_string(),
                eval_name: "pointing".to_string(),
                case_name: "a-case".to_string(),
                repetition: 1,
                turn_results: vec![TurnResult {
                    screenshot: "desktop".to_string(),
                    latency: Duration::from_secs(2),
                    vote_tokens: Vec::new(),
                    guidance: None,
                    session_summary: None,
                    turn_grade: TurnGrade {
                        failure: Some("target".to_string()),
                        offset_pixels: None,
                        left_the_route: false,
                        missing_fact: None,
                    },
                }],
            },
            CaseResult {
                model: "gemini-4-neon".to_string(),
                eval_name: "pointing".to_string(),
                case_name: "a-case".to_string(),
                repetition: 1,
                turn_results: vec![TurnResult {
                    screenshot: "desktop".to_string(),
                    latency: Duration::from_secs(2),
                    vote_tokens: Vec::new(),
                    guidance: None,
                    session_summary: None,
                    turn_grade: TurnGrade {
                        failure: None,
                        offset_pixels: None,
                        left_the_route: false,
                        missing_fact: None,
                    },
                }],
            },
        ];

        // Exercise
        let model = model_json("gpt-6.2-sol", &evals, &case_results);

        // Verify
        assert_eq!(model["evals"], json!([{ "name": "pointing", "passed_cases": 1, "played_cases": 2 }]));
    }

    #[test]
    fn a_played_case_lists_the_grade_of_each_turn_played() {
        // Setup SUT
        let eval = Eval { name: "multi-step".to_string(), cases: Vec::new() };
        let eval_case: EvalCase = serde_json::from_str(
            r#"{"name": "a-case", "language": "italian", "request": "Crea una cartella", "turns": [{"screenshot": "desktop", "kinds": ["click_step"]}]}"#,
        )
        .unwrap();
        let case_results = [CaseResult {
            model: "gpt-6.2-sol".to_string(),
            eval_name: "multi-step".to_string(),
            case_name: "a-case".to_string(),
            repetition: 1,
            turn_results: vec![
                TurnResult {
                    screenshot: "desktop".to_string(),
                    latency: Duration::from_secs(2),
                    vote_tokens: Vec::new(),
                    guidance: None,
                    session_summary: None,
                    turn_grade: TurnGrade {
                        failure: None,
                        offset_pixels: None,
                        left_the_route: false,
                        missing_fact: None,
                    },
                },
                TurnResult {
                    screenshot: "desktop".to_string(),
                    latency: Duration::from_secs(2),
                    vote_tokens: Vec::new(),
                    guidance: None,
                    session_summary: None,
                    turn_grade: TurnGrade {
                        failure: Some("target".to_string()),
                        offset_pixels: None,
                        left_the_route: false,
                        missing_fact: None,
                    },
                },
            ],
        }];

        // Exercise
        let case_result = case_result_json("gpt-6.2-sol", &eval, &eval_case, &case_results);

        // Verify
        assert_eq!(
            case_result,
            json!({
                "model": "gpt-6.2-sol",
                "played": true,
                "passed": false,
                "turns": [
                    {
                        "guidance": null,
                        "failure": null,
                        "offset_pixels": null,
                        "left_the_route": false,
                        "missing_fact": null,
                    },
                    {
                        "guidance": null,
                        "failure": "target",
                        "offset_pixels": null,
                        "left_the_route": false,
                        "missing_fact": null,
                    },
                ],
            })
        );
    }

    #[test]
    fn a_case_that_a_model_did_not_play_says_so() {
        // Setup SUT
        let eval = Eval { name: "pointing".to_string(), cases: Vec::new() };
        let eval_case: EvalCase = serde_json::from_str(
            r#"{"name": "a-case", "language": "italian", "request": "Che ore sono?", "turns": [{"screenshot": "desktop", "kinds": ["indication"]}]}"#,
        )
        .unwrap();

        // Exercise
        let case_result = case_result_json("gpt-6.2-sol", &eval, &eval_case, &[]);

        // Verify
        assert_eq!(case_result, json!({ "model": "gpt-6.2-sol", "played": false }));
    }
}
