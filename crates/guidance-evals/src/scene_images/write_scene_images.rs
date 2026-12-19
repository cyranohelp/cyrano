use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use cyrano_ai_support_session::{Language, State};
use cyrano_ui::render_scene_image;
use serde::Deserialize;
use serde_json::Value;

use crate::eval_cases::{CaseScreenshot, Eval, EvalCase};
use crate::scene_images::expected_guidance::expected_guidance;
use crate::scene_images::expected_text::ExpectedText;
use crate::scene_images::guidance_of_json::guidance_of_json;
use crate::scene_images::scene_state::scene_state;

/// What a scene image needs of a `benchmark.json` that `benchmark_json`
/// wrote. Its other fields are not needed.
#[derive(Deserialize)]
struct BenchmarkRecord {
    cases: Vec<CaseRecord>,
}

#[derive(Deserialize)]
struct CaseRecord {
    eval: String,
    name: String,
    turns: Vec<TurnRecord>,
    results: Vec<ResultRecord>,
}

#[derive(Deserialize)]
struct TurnRecord {
    screenshot: String,
    screenshot_sha256: String,
}

#[derive(Deserialize)]
struct ResultRecord {
    model: String,
    /// The turns played, none for a case that the model did not play.
    #[serde(default)]
    turns: Vec<PlayedTurnRecord>,
}

#[derive(Deserialize)]
struct PlayedTurnRecord {
    guidance: Option<Value>,
}

/// One scene image to render: where it goes, and what it shows.
struct SceneImageJob {
    path: PathBuf,
    state: State,
    language: Language,
    screenshot: String,
}

/// Writes the scene images of the benchmark at `benchmark_path` into
/// `directory`: what the desktop app shows over each screen, as its own code
/// paints it, the overlay and the panel alone over transparency, which the
/// site's benchmarks page lays over the screenshot. For each answer that has a
/// guidance, in `<eval>/<case>/<turn>-<model>.png`, and for each screen's
/// expected answer, in `<eval>/<case>/<turn>-expected.png`. Refuses a
/// benchmark whose case has changed its screens, or whose screenshot has been
/// captured again, since the run: its answers were to the screens of then.
/// Renders on every core, as each image takes a while. Returns how many it
/// wrote.
pub(crate) fn write_scene_images(
    benchmark_path: &Path,
    directory: &Path,
    evals: &[Eval],
    screenshots: &HashMap<String, CaseScreenshot>,
) -> Result<usize, String> {
    let describe = |error: &dyn std::fmt::Display| format!("{}: {error}", benchmark_path.display());
    let benchmark_text = std::fs::read_to_string(benchmark_path).map_err(|error| describe(&error))?;
    let benchmark: BenchmarkRecord = serde_json::from_str(&benchmark_text).map_err(|error| describe(&error))?;
    let mut scene_image_jobs = Vec::new();
    for case_record in benchmark.cases {
        let eval_case = evals
            .iter()
            .filter(|eval| eval.name == case_record.eval)
            .flat_map(|eval| &eval.cases)
            .find(|eval_case| eval_case.name == case_record.name)
            .ok_or_else(|| {
                format!("the benchmark's case {} of {} is not in cases/", case_record.name, case_record.eval)
            })?;
        check_unchanged(&case_record, eval_case, screenshots)?;
        let language = eval_case.desktop_app_language.unwrap_or(eval_case.language).language();
        let expected_text = ExpectedText::of(eval_case.desktop_app_language.unwrap_or(eval_case.language));
        let case_directory = directory.join(&case_record.eval).join(&case_record.name);
        for (turn_index, (case_turn, turn_record)) in eval_case.turns.iter().zip(&case_record.turns).enumerate() {
            let turn_number = turn_index as u32 + 1;
            scene_image_jobs.push(SceneImageJob {
                path: case_directory.join(format!("{turn_number}-expected.png")),
                state: scene_state(
                    expected_guidance(case_turn, &screenshots[&turn_record.screenshot], &expected_text),
                    turn_number,
                ),
                language,
                screenshot: turn_record.screenshot.clone(),
            });
            for result_record in &case_record.results {
                let Some(guidance_value) =
                    result_record.turns.get(turn_index).and_then(|played_turn| played_turn.guidance.clone())
                else {
                    continue;
                };
                let guidance = guidance_of_json(guidance_value).map_err(|problem| {
                    format!("{} of {}, turn {turn_number}: {problem}", case_record.name, result_record.model)
                })?;
                scene_image_jobs.push(SceneImageJob {
                    path: case_directory.join(format!("{turn_number}-{}.png", result_record.model)),
                    state: scene_state(guidance, turn_number),
                    language,
                    screenshot: turn_record.screenshot.clone(),
                });
            }
        }
    }
    let scene_image_count = scene_image_jobs.len();
    let scene_image_jobs = Mutex::new(scene_image_jobs);
    let thread_count = std::thread::available_parallelism().map_or(1, usize::from);
    let failures: Vec<String> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..thread_count)
            .map(|_| {
                scope.spawn(|| {
                    let mut failures = Vec::new();
                    // A poisoned lock means another worker panicked, which the
                    // scope reports when it ends.
                    while let Some(scene_image_job) = scene_image_jobs.lock().ok().and_then(|mut jobs| jobs.pop()) {
                        if let Err(failure) = write_scene_image(scene_image_job, screenshots) {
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
        None => Ok(scene_image_count),
    }
}

/// Refuses `case_record` if its case no longer has the same screens, or a
/// screen's screenshot has been captured again, since the run.
fn check_unchanged(
    case_record: &CaseRecord,
    eval_case: &EvalCase,
    screenshots: &HashMap<String, CaseScreenshot>,
) -> Result<(), String> {
    let same_screens = eval_case.turns.len() == case_record.turns.len()
        && eval_case
            .turns
            .iter()
            .zip(&case_record.turns)
            .all(|(case_turn, turn_record)| case_turn.screenshot == turn_record.screenshot);
    if !same_screens {
        return Err(format!(
            "the case {} of {} has other screens than when the benchmark ran: run the evals again and import the run",
            case_record.name, case_record.eval
        ));
    }
    for turn_record in &case_record.turns {
        // `load_eval_cases` loads every screenshot that a case names.
        if screenshots[&turn_record.screenshot].sha256 != turn_record.screenshot_sha256 {
            return Err(format!(
                "the screenshot {} has been captured again since the benchmark ran: run the evals again and import \
                 the run",
                turn_record.screenshot
            ));
        }
    }
    Ok(())
}

fn write_scene_image(
    scene_image_job: SceneImageJob,
    screenshots: &HashMap<String, CaseScreenshot>,
) -> Result<(), String> {
    let screenshot = &screenshots[&scene_image_job.screenshot].screenshot;
    let scene_image = render_scene_image(
        screenshot.width,
        screenshot.height,
        screenshot.scale_factor as f32,
        scene_image_job.state,
        scene_image_job.language,
    );
    let describe = |error: &dyn std::fmt::Display| format!("{}: {error}", scene_image_job.path.display());
    if let Some(directory) = scene_image_job.path.parent() {
        std::fs::create_dir_all(directory).map_err(|error| describe(&error))?;
    }
    scene_image.save(&scene_image_job.path).map_err(|error| describe(&error))
}
