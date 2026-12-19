use std::collections::HashMap;
use std::path::Path;

use serde::Deserialize;
use serde_json::Value;

use crate::eval_cases::{CaseScreenshot, Eval, EvalCase};

/// What the scene images need of a `benchmark.json` that `benchmark_json`
/// wrote. Its other fields are not needed.
#[derive(Deserialize)]
pub(crate) struct BenchmarkRecord {
    pub(crate) cases: Vec<CaseRecord>,
}

#[derive(Deserialize)]
pub(crate) struct CaseRecord {
    pub(crate) eval: String,
    pub(crate) name: String,
    pub(crate) turns: Vec<TurnRecord>,
    pub(crate) results: Vec<ResultRecord>,
}

#[derive(Deserialize)]
pub(crate) struct TurnRecord {
    pub(crate) screenshot: String,
    screenshot_sha256: String,
}

#[derive(Deserialize)]
pub(crate) struct ResultRecord {
    pub(crate) model: String,
    /// The turns played, none for a case that the model did not play.
    #[serde(default)]
    pub(crate) turns: Vec<PlayedTurnRecord>,
}

#[derive(Deserialize)]
pub(crate) struct PlayedTurnRecord {
    pub(crate) guidance: Option<Value>,
}

impl BenchmarkRecord {
    pub(crate) fn read(benchmark_path: &Path) -> Result<BenchmarkRecord, String> {
        let describe = |error: &dyn std::fmt::Display| format!("{}: {error}", benchmark_path.display());
        let benchmark_text = std::fs::read_to_string(benchmark_path).map_err(|error| describe(&error))?;
        serde_json::from_str(&benchmark_text).map_err(|error| describe(&error))
    }

    /// The case in `evals` of each of the benchmark's cases, in its order.
    /// Refuses the benchmark if a case is gone, has other screens, or has a
    /// screenshot captured again since the run: its answers were to the
    /// screens of then, and a page built from it would show them over others.
    pub(crate) fn unchanged_cases<'a>(
        &self,
        evals: &'a [Eval],
        screenshots: &HashMap<String, CaseScreenshot>,
    ) -> Result<Vec<&'a EvalCase>, String> {
        let run_again = "run the evals again and import the run";
        self.cases
            .iter()
            .map(|case_record| {
                let eval_case = evals
                    .iter()
                    .filter(|eval| eval.name == case_record.eval)
                    .flat_map(|eval| &eval.cases)
                    .find(|eval_case| eval_case.name == case_record.name)
                    .ok_or_else(|| {
                        format!(
                            "the case {} of {} is gone since the benchmark ran: {run_again}",
                            case_record.name, case_record.eval
                        )
                    })?;
                let same_screens = eval_case.turns.len() == case_record.turns.len()
                    && eval_case
                        .turns
                        .iter()
                        .zip(&case_record.turns)
                        .all(|(case_turn, turn_record)| case_turn.screenshot == turn_record.screenshot);
                if !same_screens {
                    return Err(format!(
                        "the case {} of {} has other screens than when the benchmark ran: {run_again}",
                        case_record.name, case_record.eval
                    ));
                }
                for turn_record in &case_record.turns {
                    // `load_eval_cases` loads every screenshot that a case
                    // names, and the case names the same as the record.
                    if screenshots[&turn_record.screenshot].sha256 != turn_record.screenshot_sha256 {
                        return Err(format!(
                            "the screenshot {} has been captured again since the benchmark ran: {run_again}",
                            turn_record.screenshot
                        ));
                    }
                }
                Ok(eval_case)
            })
            .collect()
    }
}
