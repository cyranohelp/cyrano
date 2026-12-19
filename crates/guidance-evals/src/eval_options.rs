use std::path::PathBuf;

use cyrano_configuration::OpenAiOptions;

/// Cases played at once by default: enough to finish in minutes, few enough
/// to stay under the AI providers' rate limits. Each case sends one query per vote at
/// once, so a run sends this times the votes; a refused query is not retried
/// and fails its case.
const DEFAULT_PARALLEL_CASES: usize = 8;

/// What a run of the evals runs, from the arguments of `mise run guidance-evals`:
///
/// - `--models <a,b>`: the guidance models, by their providers' names, those
///   starting with `gemini-` Gemini's and every other OpenAI's; the desktop app's
///   default model for OpenAI when omitted.
/// - `--evals <a,b>`: the evals, by their files in `cases/`; all when omitted.
/// - `--cases <text>`: only the cases whose name contains the text.
/// - `--votes <n>`: queries per turn, combined by a vote; 1 by default.
/// - `--repetitions <n>`: repetitions of each case; 1 by default.
/// - `--parallel <n>`: cases run at once; 8 by default.
/// - `--review-targets`: send nothing, and write only the review page of
///   the cases' targets, to check them.
/// - `--scene-images-of <benchmark.json>` and `--scene-images-into
///   <directory>`: send nothing, and write only the scene images of the
///   benchmark into the directory, for the site's benchmarks page.
/// - `--check-benchmark <benchmark.json>`: send nothing, and only check that
///   the benchmark's cases and screenshots are as when it ran, as painting its
///   scene images requires.
pub(crate) struct EvalOptions {
    pub(crate) models: Vec<String>,
    pub(crate) eval_names: Option<Vec<String>>,
    pub(crate) case_filter: Option<String>,
    pub(crate) votes: usize,
    pub(crate) repetitions: usize,
    pub(crate) parallel_cases: usize,
    pub(crate) review_targets: bool,
    pub(crate) scene_images_of: Option<PathBuf>,
    pub(crate) scene_images_into: Option<PathBuf>,
    pub(crate) check_benchmark: Option<PathBuf>,
}

impl EvalOptions {
    pub(crate) fn parse(mut arguments: impl Iterator<Item = String>) -> Result<EvalOptions, String> {
        let mut eval_options = EvalOptions {
            models: vec![OpenAiOptions::DEFAULT_GUIDANCE_MODEL.to_string()],
            eval_names: None,
            case_filter: None,
            votes: 1,
            repetitions: 1,
            parallel_cases: DEFAULT_PARALLEL_CASES,
            review_targets: false,
            scene_images_of: None,
            scene_images_into: None,
            check_benchmark: None,
        };
        while let Some(option) = arguments.next() {
            if option == "--review-targets" {
                eval_options.review_targets = true;
                continue;
            }
            let value = arguments.next().ok_or_else(|| format!("{option} needs a value"))?;
            match option.as_str() {
                "--models" => eval_options.models = comma_separated(&value),
                "--evals" => eval_options.eval_names = Some(comma_separated(&value)),
                "--cases" => eval_options.case_filter = Some(value),
                "--votes" => eval_options.votes = positive_number(&option, &value)?,
                "--repetitions" => eval_options.repetitions = positive_number(&option, &value)?,
                "--parallel" => eval_options.parallel_cases = positive_number(&option, &value)?,
                "--scene-images-of" => eval_options.scene_images_of = Some(PathBuf::from(value)),
                "--scene-images-into" => eval_options.scene_images_into = Some(PathBuf::from(value)),
                "--check-benchmark" => eval_options.check_benchmark = Some(PathBuf::from(value)),
                _ => return Err(format!("unknown option {option}")),
            }
        }
        Ok(eval_options)
    }
}

fn comma_separated(value: &str) -> Vec<String> {
    value.split(',').map(str::trim).filter(|item| !item.is_empty()).map(str::to_string).collect()
}

fn positive_number(option: &str, value: &str) -> Result<usize, String> {
    match value.parse::<usize>() {
        Ok(number) if number > 0 => Ok(number),
        _ => Err(format!("{option} needs a positive number, not {value}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arguments(text: &str) -> impl Iterator<Item = String> {
        text.split_whitespace().map(str::to_string).collect::<Vec<_>>().into_iter()
    }

    #[test]
    fn no_arguments_run_the_desktop_apps_default_model_once_without_votes() {
        // Exercise
        let eval_options = EvalOptions::parse(arguments("")).unwrap();

        // Verify
        assert_eq!(eval_options.models, vec![OpenAiOptions::DEFAULT_GUIDANCE_MODEL.to_string()]);
        assert_eq!((eval_options.votes, eval_options.repetitions), (1, 1));
    }

    #[test]
    fn comma_separated_models_are_each_listed() {
        // Exercise
        let eval_options = EvalOptions::parse(arguments("--models gpt-6.1-terra,gpt-6-luna")).unwrap();

        // Verify
        assert_eq!(eval_options.models, vec!["gpt-6.1-terra".to_string(), "gpt-6-luna".to_string()]);
    }

    #[test]
    fn reviewing_targets_takes_no_value() {
        // Exercise
        let eval_options = EvalOptions::parse(arguments("--review-targets --evals pointing")).unwrap();

        // Verify
        assert!(eval_options.review_targets);
        assert_eq!(eval_options.eval_names, Some(vec!["pointing".to_string()]));
    }

    #[test]
    fn zero_votes_are_refused() {
        // Exercise
        let result = EvalOptions::parse(arguments("--votes 0"));

        // Verify
        assert_eq!(result.err(), Some("--votes needs a positive number, not 0".to_string()));
    }

    #[test]
    fn an_unknown_option_is_refused() {
        // Exercise
        let result = EvalOptions::parse(arguments("--model gpt-6.1-terra"));

        // Verify
        assert_eq!(result.err(), Some("unknown option --model".to_string()));
    }
}
