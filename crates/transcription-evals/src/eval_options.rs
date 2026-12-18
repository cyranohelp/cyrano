use cyrano_configuration::{GeminiOptions, OpenAiOptions};

/// Clips streamed at once by default: each streams for as long as it lasts,
/// so a run takes minutes, and few enough streams stay open at once for the
/// AI providers' limits.
const DEFAULT_PARALLEL_CLIPS: usize = 4;

/// What a run of the evals runs, from the arguments of
/// `mise run transcription-evals`:
///
/// - `--models <a,b>`: the transcription models, by their providers' names,
///   those starting with `gemini-` Gemini's and every other OpenAI's; the
///   desktop app's model of each provider when omitted.
/// - `--clips <text>`: only the clips whose name contains the text, such as
///   a language.
/// - `--repetitions <n>`: repetitions of each clip; 1 by default.
/// - `--parallel <n>`: clips streamed at once; 4 by default.
pub(crate) struct EvalOptions {
    pub(crate) models: Vec<String>,
    pub(crate) clip_filter: Option<String>,
    pub(crate) repetitions: usize,
    pub(crate) parallel_clips: usize,
}

impl EvalOptions {
    pub(crate) fn parse(mut arguments: impl Iterator<Item = String>) -> Result<EvalOptions, String> {
        let mut eval_options = EvalOptions {
            models: vec![
                OpenAiOptions::DEFAULT_TRANSCRIPTION_MODEL.to_string(),
                GeminiOptions::DEFAULT_TRANSCRIPTION_MODEL.to_string(),
            ],
            clip_filter: None,
            repetitions: 1,
            parallel_clips: DEFAULT_PARALLEL_CLIPS,
        };
        while let Some(option) = arguments.next() {
            let value = arguments.next().ok_or_else(|| format!("{option} needs a value"))?;
            match option.as_str() {
                "--models" => eval_options.models = comma_separated(&value),
                "--clips" => eval_options.clip_filter = Some(value),
                "--repetitions" => eval_options.repetitions = positive_number(&option, &value)?,
                "--parallel" => eval_options.parallel_clips = positive_number(&option, &value)?,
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
    fn no_arguments_run_the_desktop_apps_model_of_each_provider_once() {
        // Exercise
        let eval_options = EvalOptions::parse(arguments("")).unwrap();

        // Verify
        assert_eq!(
            eval_options.models,
            vec![
                OpenAiOptions::DEFAULT_TRANSCRIPTION_MODEL.to_string(),
                GeminiOptions::DEFAULT_TRANSCRIPTION_MODEL.to_string()
            ]
        );
        assert_eq!(eval_options.repetitions, 1);
    }

    #[test]
    fn comma_separated_models_are_each_listed() {
        // Exercise
        let eval_options =
            EvalOptions::parse(arguments("--models gemini-3.5-transcribe-live,gemini-transcribe-live-1")).unwrap();

        // Verify
        assert_eq!(
            eval_options.models,
            vec!["gemini-3.5-transcribe-live".to_string(), "gemini-transcribe-live-1".to_string()]
        );
    }

    #[test]
    fn zero_repetitions_are_refused() {
        // Exercise
        let result = EvalOptions::parse(arguments("--repetitions 0"));

        // Verify
        assert_eq!(result.err(), Some("--repetitions needs a positive number, not 0".to_string()));
    }

    #[test]
    fn an_unknown_option_is_refused() {
        // Exercise
        let result = EvalOptions::parse(arguments("--model gpt-live-transcribe"));

        // Verify
        assert_eq!(result.err(), Some("unknown option --model".to_string()));
    }
}
