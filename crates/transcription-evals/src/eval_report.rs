use std::fmt::Write;
use std::time::Duration;

use cyrano_ai_support_session::Language;

use crate::clip::Clip;
use crate::clip_result::ClipResult;
use crate::eval_options::EvalOptions;
use crate::language_name::language_name;
use crate::word_errors::WordErrors;

/// The report of a run, in Markdown: the word error rate of each model in
/// each language, its streams, and every transcript that differs from its
/// clip's text. A failed stream counts as an empty transcript.
pub(crate) fn eval_report(eval_options: &EvalOptions, clips: &[Clip], clip_results: &[ClipResult]) -> String {
    let languages: Vec<Language> =
        Language::ALL.into_iter().filter(|language| clips.iter().any(|clip| clip.language == *language)).collect();
    let mut report = format!(
        "# Transcription evals\n\nWord error rate: the words substituted, inserted or deleted, over the clips' \
         words, ignoring case, punctuation and hyphens. Repetitions of each clip: {}.\n\n## Word error rate\n\n| Model | All |",
        eval_options.repetitions
    );
    for language in &languages {
        let _ = write!(report, " {} |", capitalized(language_name(*language)));
    }
    let _ = write!(report, "\n| --- | --- |{}\n", " --- |".repeat(languages.len()));
    for model in &eval_options.models {
        let model_results: Vec<&ClipResult> =
            clip_results.iter().filter(|clip_result| &clip_result.model == model).collect();
        let _ = write!(report, "| {model} | {} |", rate(word_errors(clips, &model_results)));
        for language in &languages {
            let language_results: Vec<&ClipResult> =
                model_results.iter().copied().filter(|clip_result| clip_result.language == *language).collect();
            let _ = write!(report, " {} |", rate(word_errors(clips, &language_results)));
        }
        report.push('\n');
    }
    report.push_str(
        "\n## Streams\n\nLatency: from the end of the audio to the final transcript.\n\n\
         | Model | Exact transcripts | Failed streams | Latency p50 | Latency p90 | Slowest | Audio streamed |\n\
         | --- | --- | --- | --- | --- | --- | --- |\n",
    );
    let mut differences = String::new();
    for model in &eval_options.models {
        let model_results: Vec<&ClipResult> =
            clip_results.iter().filter(|clip_result| &clip_result.model == model).collect();
        let mut exact_count = 0;
        let mut failed_count = 0;
        for clip_result in &model_results {
            let expected_text = expected_text(clips, clip_result);
            match &clip_result.transcript {
                Ok(transcript) => {
                    let clip_word_errors = WordErrors::between(expected_text, transcript);
                    if clip_word_errors.errors == 0 {
                        exact_count += 1;
                        continue;
                    }
                    let _ = writeln!(
                        differences,
                        "- {model}, {} (repetition {}), {}: \"{transcript}\", for \"{expected_text}\"",
                        clip_result.clip_name,
                        clip_result.repetition,
                        rate(clip_word_errors),
                    );
                }
                Err(error) => {
                    failed_count += 1;
                    let _ = writeln!(
                        differences,
                        "- {model}, {} (repetition {}): failed: {error}",
                        clip_result.clip_name, clip_result.repetition
                    );
                }
            }
        }
        let mut latencies: Vec<Duration> = model_results
            .iter()
            .filter(|clip_result| clip_result.transcript.is_ok())
            .map(|clip_result| clip_result.latency)
            .collect();
        latencies.sort();
        let streamed_seconds: f64 = model_results.iter().map(|clip_result| clip_result.streamed_seconds).sum();
        let _ = writeln!(
            report,
            "| {model} | {exact_count}/{} | {failed_count} | {} | {} | {} | {streamed_seconds:.0} s |",
            model_results.len(),
            seconds(percentile(&latencies, 50)),
            seconds(percentile(&latencies, 90)),
            seconds(latencies.last()),
        );
    }
    if !differences.is_empty() {
        let _ = write!(report, "\n## Transcripts that differ\n\n{differences}");
    }
    report
}

fn expected_text<'a>(clips: &'a [Clip], clip_result: &ClipResult) -> &'a str {
    clips
        .iter()
        .find(|clip| clip.name == clip_result.clip_name)
        .map(|clip| clip.expected_text.as_str())
        .expect("every result is of a clip of the run")
}

/// The word errors of `clip_results` together, a failed stream's as an empty
/// transcript's.
fn word_errors(clips: &[Clip], clip_results: &[&ClipResult]) -> WordErrors {
    clip_results.iter().fold(WordErrors::default(), |word_errors, clip_result| {
        let transcript = clip_result.transcript.as_deref().unwrap_or("");
        word_errors.add(WordErrors::between(expected_text(clips, clip_result), transcript))
    })
}

fn rate(word_errors: WordErrors) -> String {
    word_errors.rate_percent().map_or("–".to_string(), |rate_percent| format!("{rate_percent:.1}%"))
}

fn capitalized(name: &str) -> String {
    let mut characters = name.chars();
    characters.next().map_or(String::new(), |first| first.to_uppercase().chain(characters).collect())
}

/// The value below which `percent` of the sorted `values` lie, by the
/// nearest rank.
fn percentile<T>(sorted_values: &[T], percent: usize) -> Option<&T> {
    let rank = (sorted_values.len() * percent).div_ceil(100);
    sorted_values.get(rank.saturating_sub(1))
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
    fn a_failed_stream_misses_every_word_of_its_clip_in_the_models_word_error_rates() {
        // Setup SUT
        let eval_options = EvalOptions {
            models: vec!["gpt-live-transcribe".to_string()],
            clip_filter: None,
            repetitions: 1,
            parallel_clips: 1,
        };
        let clips = vec![
            Clip {
                name: "italian-print".to_string(),
                language: Language::Italian,
                expected_text: "Voglio stampare.".to_string(),
                samples: Vec::new(),
                sample_rate: 16_000,
            },
            Clip {
                name: "lithuanian-bigger-text".to_string(),
                language: Language::Lithuanian,
                expected_text: "Kaip padidinti tekstą?".to_string(),
                samples: Vec::new(),
                sample_rate: 16_000,
            },
        ];

        // Exercise
        let clip_results = vec![
            ClipResult {
                model: "gpt-live-transcribe".to_string(),
                clip_name: "italian-print".to_string(),
                language: Language::Italian,
                repetition: 1,
                transcript: Ok("Voglio stampare".to_string()),
                latency: Duration::from_millis(700),
                streamed_seconds: 2.0,
            },
            ClipResult {
                model: "gpt-live-transcribe".to_string(),
                clip_name: "lithuanian-bigger-text".to_string(),
                language: Language::Lithuanian,
                repetition: 1,
                transcript: Err("OpenAI closed the stream".to_string()),
                latency: Duration::from_millis(100),
                streamed_seconds: 3.0,
            },
        ];
        let report = eval_report(&eval_options, &clips, &clip_results);

        // Verify
        assert!(report.contains("| Model | All | Italian | Lithuanian |\n"), "{report}");
        assert!(report.contains("| gpt-live-transcribe | 60.0% | 0.0% | 100.0% |\n"), "{report}");
    }

    #[test]
    fn a_language_name_is_capitalized_for_the_report() {
        // Exercise and verify
        assert_eq!(capitalized("lithuanian"), "Lithuanian");
    }
}
