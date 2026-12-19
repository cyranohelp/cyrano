//! The guidance model's evals: requests on captured screenshots, sent
//! through the desktop app's own guidance model, graded, and reported per model
//! in `results/<run>/`, with a page to review every turn and the benchmark
//! that the site's benchmarks page shows, with what the desktop app shows
//! for each answer. `mise run guidance-evals`
//! runs them; they cost money, so the QA never does. The provider keys come
//! from `OPENAI_API_KEY` and `GEMINI_API_KEY`.

mod case_memory;
mod case_result;
mod eval_cases;
mod eval_options;
mod grading;
mod model_price;
mod overlays;
mod play_case;
mod provider_keys;
mod reports;
mod run_evals;
mod turn_result;
mod vote;

use std::path::Path;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::eval_cases::load_eval_cases;
use crate::eval_options::EvalOptions;
use crate::overlays::write_overlays;
use crate::provider_keys::ProviderKeys;
use crate::reports::benchmark_json;
use crate::reports::eval_report;
use crate::reports::review_page;
use crate::reports::turns_jsonl;
use crate::run_evals::run_evals;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("guidance-evals: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let eval_options = EvalOptions::parse(std::env::args().skip(1))?;
    let crate_directory = Path::new(env!("CARGO_MANIFEST_DIR"));
    if let Some(run_directory) = &eval_options.overlays_of {
        let (evals, screenshots) = load_eval_cases(crate_directory, None, None)?;
        let overlay_count = write_overlays(run_directory, &evals, &screenshots)?;
        println!("{overlay_count} overlays in {}", run_directory.join("overlays").display());
        return Ok(());
    }
    let (evals, screenshots) =
        load_eval_cases(crate_directory, eval_options.eval_names.as_deref(), eval_options.case_filter.as_deref())?;
    if evals.is_empty() {
        return Err("no case matches".to_string());
    }
    let run_seconds = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    let results_directory = crate_directory.join("results").join(run_seconds.to_string());
    let describe = |error: std::io::Error| format!("{}: {error}", results_directory.display());
    if eval_options.review_targets {
        std::fs::create_dir_all(&results_directory).map_err(describe)?;
        let review_path = results_directory.join("review.html");
        std::fs::write(&review_path, review_page(&evals, &screenshots, None)).map_err(describe)?;
        println!("Review of the targets in {}", review_path.display());
        return Ok(());
    }
    let provider_keys = ProviderKeys::of_environment(&eval_options.models)?;
    let case_results = run_evals(&eval_options, &provider_keys, &evals, &screenshots);
    let eval_names: Vec<&str> = evals.iter().map(|eval| eval.name.as_str()).collect();
    let report = eval_report(&eval_options, &eval_names, &case_results);
    std::fs::create_dir_all(&results_directory).map_err(describe)?;
    std::fs::write(results_directory.join("report.md"), &report).map_err(describe)?;
    std::fs::write(results_directory.join("turns.jsonl"), turns_jsonl(&case_results)).map_err(describe)?;
    let benchmark = benchmark_json(&eval_options, &evals, &screenshots, &case_results, run_seconds);
    std::fs::write(results_directory.join("benchmark.json"), format!("{benchmark:#}\n")).map_err(describe)?;
    let review_page = review_page(&evals, &screenshots, Some(&case_results));
    std::fs::write(results_directory.join("review.html"), review_page).map_err(describe)?;
    if eval_options.overlays {
        write_overlays(&results_directory, &evals, &screenshots)?;
    }
    println!("{report}\nResults in {}, to review in review.html", results_directory.display());
    Ok(())
}
