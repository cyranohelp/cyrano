use std::fmt::Write;
use std::time::Duration;

use crate::case_result::CaseResult;
use crate::eval_options::EvalOptions;

/// The report of a run, in Markdown: per eval, a table of the models and
/// the failures of each.
pub(crate) fn eval_report(eval_options: &EvalOptions, eval_names: &[&str], case_results: &[CaseResult]) -> String {
    let mut report = format!(
        "# Guidance model evals\n\nVotes per turn: {}. Repetitions of each case: {}.\n",
        eval_options.votes, eval_options.repetitions
    );
    for eval_name in eval_names {
        let _ = write!(
            report,
            "\n## {eval_name}\n\n| Model | Passed | Latency p50 | Latency p90 | Slowest | Median offset of hits |\n\
             | --- | --- | --- | --- | --- | --- |\n"
        );
        let mut failures = String::new();
        for model in &eval_options.models {
            let model_results: Vec<&CaseResult> = case_results
                .iter()
                .filter(|case_result| &case_result.eval_name == eval_name && &case_result.model == model)
                .collect();
            let passed_count = model_results.iter().filter(|case_result| case_result.passed()).count();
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
            let _ = writeln!(
                report,
                "| {model} | {passed_count}/{} ({:.0}%) | {} | {} | {} | {} |",
                model_results.len(),
                percentage(passed_count, model_results.len()),
                seconds(percentile(&latencies, 50)),
                seconds(percentile(&latencies, 90)),
                seconds(latencies.last()),
                percentile(&hit_offsets, 50).map_or("–".to_string(), |offset| format!("{offset:.0} px")),
            );
            for case_result in model_results {
                if let Some(failure) = case_result.failure() {
                    let _ = writeln!(
                        failures,
                        "- {model}, {} (repetition {}): {failure}",
                        case_result.case_name, case_result.repetition
                    );
                }
            }
        }
        if !failures.is_empty() {
            let _ = write!(report, "\n### Failures\n\n{failures}");
        }
    }
    report
}

/// The value below which `percent` of the sorted `values` lie, by the
/// nearest rank.
fn percentile<T>(sorted_values: &[T], percent: usize) -> Option<&T> {
    let rank = (sorted_values.len() * percent).div_ceil(100);
    sorted_values.get(rank.saturating_sub(1))
}

fn percentage(count: usize, total: usize) -> f64 {
    if total == 0 { 0.0 } else { count as f64 * 100.0 / total as f64 }
}

fn seconds(latency: Option<&Duration>) -> String {
    latency.map_or("–".to_string(), |latency| format!("{:.1} s", latency.as_secs_f64()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_median_of_four_values_is_the_second() {
        // Exercise and verify
        assert_eq!(percentile(&[1, 2, 3, 4], 50), Some(&2));
    }

    #[test]
    fn the_ninetieth_percentile_of_ten_values_is_the_ninth() {
        // Exercise and verify
        assert_eq!(percentile(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10], 90), Some(&9));
    }

    #[test]
    fn no_values_have_no_percentile() {
        // Exercise and verify
        assert_eq!(percentile::<u32>(&[], 50), None);
    }
}
