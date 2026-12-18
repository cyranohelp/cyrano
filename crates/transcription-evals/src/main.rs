//! The transcription evals: made-up spoken requests, streamed through
//! the desktop app's own speech recognizers as a microphone would record
//! them, graded by the word error rate of the final transcript, and reported
//! per model and language in `results/<run>/report.md`.
//! `mise run transcription-evals` runs them; they cost money, so the QA never
//! does. The provider keys come from `OPENAI_API_KEY` and `GEMINI_API_KEY`.

mod clip;
mod clip_result;
mod eval_options;
mod eval_report;
mod language_name;
mod load_clips;
mod provider_keys;
mod run_evals;
mod stream_clip;
mod word_errors;

use std::path::Path;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::eval_options::EvalOptions;
use crate::eval_report::eval_report;
use crate::load_clips::load_clips;
use crate::provider_keys::ProviderKeys;
use crate::run_evals::run_evals;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("transcription-evals: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let eval_options = EvalOptions::parse(std::env::args().skip(1))?;
    let crate_directory = Path::new(env!("CARGO_MANIFEST_DIR"));
    let clips = load_clips(&crate_directory.join("clips"), eval_options.clip_filter.as_deref())?;
    if clips.is_empty() {
        return Err("no clip matches".to_string());
    }
    let provider_keys = ProviderKeys::of_environment(&eval_options.models)?;
    let clip_results = run_evals(&eval_options, &provider_keys, &clips);
    let report = eval_report(&eval_options, &clips, &clip_results);
    let run_seconds = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    let results_directory = crate_directory.join("results").join(run_seconds.to_string());
    let describe = |error: std::io::Error| format!("{}: {error}", results_directory.display());
    std::fs::create_dir_all(&results_directory).map_err(describe)?;
    std::fs::write(results_directory.join("report.md"), &report).map_err(describe)?;
    println!("{report}\nReport in {}", results_directory.join("report.md").display());
    Ok(())
}
