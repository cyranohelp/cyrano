use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use cyrano_ai_support_session::{Language, State};
use cyrano_ui::render_overlay;
use serde::Deserialize;
use serde_json::Value;

use crate::eval_cases::{CaseScreenshot, Eval, EvalCase};
use crate::overlays::expected_guidance::expected_guidance;
use crate::overlays::expected_text::ExpectedText;
use crate::overlays::guidance_of_json::guidance_of_json;
use crate::overlays::overlay_state::overlay_state;

/// A line of `turns.jsonl`: one turn played. Its other fields are not needed.
#[derive(Deserialize)]
struct TurnLine {
    model: String,
    eval: String,
    case: String,
    repetition: usize,
    turn: u32,
    screenshot: String,
    guidance: Option<Value>,
}

/// One image to render: where it goes, and what it shows.
struct OverlayJob {
    path: PathBuf,
    state: State,
    language: Language,
    screenshot: String,
}

/// Writes what the desktop app shows over a screen, as its own code paints
/// it: the overlay and the panel alone, over transparency, which the site's
/// benchmarks page lays over the screenshot. For each turn of the first
/// repetition in the run's `turns.jsonl` in `results_directory` that has a
/// guidance, what it shows for that guidance, in
/// `overlays/<eval>/<case>/<turn>-<model>.png`; and for each turn of each case
/// played, what it would show for the expected answer, in
/// `overlays/<eval>/<case>/<turn>-expected.png`. Renders on every core, as
/// each image takes a while. Returns how many it wrote.
pub(crate) fn write_overlays(
    results_directory: &Path,
    evals: &[Eval],
    screenshots: &HashMap<String, CaseScreenshot>,
) -> Result<usize, String> {
    let turns_path = results_directory.join("turns.jsonl");
    let turns_text =
        std::fs::read_to_string(&turns_path).map_err(|error| format!("{}: {error}", turns_path.display()))?;
    let case_directory =
        |eval_name: &str, case_name: &str| results_directory.join("overlays").join(eval_name).join(case_name);
    let mut overlay_jobs = Vec::new();
    let mut played_cases = BTreeSet::new();
    for line in turns_text.lines() {
        let turn_line: TurnLine =
            serde_json::from_str(line).map_err(|error| format!("{}: {error}", turns_path.display()))?;
        if turn_line.repetition != 1 {
            continue;
        }
        played_cases.insert((turn_line.eval.clone(), turn_line.case.clone()));
        let Some(guidance_value) = turn_line.guidance else {
            continue;
        };
        let eval_case = find_case(evals, &turn_line.eval, &turn_line.case)?;
        let guidance = guidance_of_json(guidance_value).map_err(|problem| {
            format!("{} of {}, turn {}: {problem}", turn_line.case, turn_line.model, turn_line.turn)
        })?;
        overlay_jobs.push(OverlayJob {
            path: case_directory(&turn_line.eval, &turn_line.case)
                .join(format!("{}-{}.png", turn_line.turn, turn_line.model)),
            state: overlay_state(guidance, turn_line.turn),
            language: desktop_app_language(eval_case),
            screenshot: turn_line.screenshot,
        });
    }
    for (eval_name, case_name) in &played_cases {
        let eval_case = find_case(evals, eval_name, case_name)?;
        let expected_text = ExpectedText::of(eval_case.desktop_app_language.unwrap_or(eval_case.language));
        for (turn_index, case_turn) in eval_case.turns.iter().enumerate() {
            let case_screenshot = screenshot_of(screenshots, &case_turn.screenshot)?;
            let turn_number = turn_index as u32 + 1;
            overlay_jobs.push(OverlayJob {
                path: case_directory(eval_name, case_name).join(format!("{turn_number}-expected.png")),
                state: overlay_state(expected_guidance(case_turn, case_screenshot, &expected_text), turn_number),
                language: desktop_app_language(eval_case),
                screenshot: case_turn.screenshot.clone(),
            });
        }
    }
    let overlay_count = overlay_jobs.len();
    let overlay_jobs = Mutex::new(overlay_jobs);
    let thread_count = std::thread::available_parallelism().map_or(1, usize::from);
    let failures: Vec<String> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..thread_count)
            .map(|_| {
                scope.spawn(|| {
                    let mut failures = Vec::new();
                    // A poisoned lock means another worker panicked, which the
                    // scope reports when it ends.
                    while let Some(overlay_job) = overlay_jobs.lock().ok().and_then(|mut jobs| jobs.pop()) {
                        if let Err(failure) = write_overlay(overlay_job, screenshots) {
                            failures.push(failure);
                        }
                    }
                    failures
                })
            })
            .collect();
        workers.into_iter().flat_map(|worker| worker.join().unwrap_or_default()).collect()
    });
    match failures.first() {
        Some(failure) => Err(failure.clone()),
        None => Ok(overlay_count),
    }
}

fn write_overlay(overlay_job: OverlayJob, screenshots: &HashMap<String, CaseScreenshot>) -> Result<(), String> {
    let screenshot = &screenshot_of(screenshots, &overlay_job.screenshot)?.screenshot;
    let overlay = render_overlay(
        screenshot.width,
        screenshot.height,
        screenshot.scale_factor as f32,
        overlay_job.state,
        overlay_job.language,
    );
    let describe = |error: &dyn std::fmt::Display| format!("{}: {error}", overlay_job.path.display());
    if let Some(directory) = overlay_job.path.parent() {
        std::fs::create_dir_all(directory).map_err(|error| describe(&error))?;
    }
    overlay.save(&overlay_job.path).map_err(|error| describe(&error))
}

fn find_case<'a>(evals: &'a [Eval], eval_name: &str, case_name: &str) -> Result<&'a EvalCase, String> {
    evals
        .iter()
        .filter(|eval| eval.name == eval_name)
        .flat_map(|eval| &eval.cases)
        .find(|eval_case| eval_case.name == case_name)
        .ok_or_else(|| format!("the run's case {case_name} of {eval_name} is not in cases/"))
}

fn screenshot_of<'a>(
    screenshots: &'a HashMap<String, CaseScreenshot>,
    name: &str,
) -> Result<&'a CaseScreenshot, String> {
    screenshots.get(name).ok_or_else(|| format!("the run's screenshot {name} is not in screenshots/"))
}

/// The desktop app's language in `eval_case`: its own, or the request's.
fn desktop_app_language(eval_case: &EvalCase) -> Language {
    eval_case.desktop_app_language.unwrap_or(eval_case.language).language()
}
