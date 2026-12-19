use std::collections::HashMap;
use std::sync::Mutex;
use std::thread;

use cyrano_ai_support_session::GuidanceModel;
use cyrano_cloud_client::Platform;
use cyrano_configuration::{GuidanceInstructions, KeyedAiProvider};
use cyrano_gemini_guidance_model::{GeminiGuidanceModel, ThinkingLevel};
use cyrano_guidance_prompt::Desktop;
use cyrano_memory::Memory;
use cyrano_openai_guidance_model::{
    GuidanceEndpoint, OpenAiGuidanceModel, OpenAiResponses, ReasoningEffort, ResponsesAwaitingDeletion,
};

use crate::case_result::CaseResult;
use crate::eval_cases::CaseScreenshot;
use crate::eval_cases::Eval;
use crate::eval_options::EvalOptions;
use crate::play_case::play_case;
use crate::provider_keys::{ProviderKeys, model_provider};

/// Plays every case of `evals` with every model, as many times as the
/// options ask, several at once, and prints each result as it comes.
pub(crate) fn run_evals(
    eval_options: &EvalOptions,
    provider_keys: &ProviderKeys,
    evals: &[Eval],
    screenshots: &HashMap<String, CaseScreenshot>,
) -> Vec<CaseResult> {
    let mut case_repetitions = Vec::new();
    for model in &eval_options.models {
        for eval in evals {
            for eval_case in &eval.cases {
                for repetition in 1..=eval_options.repetitions {
                    case_repetitions.push((model, &eval.name, eval_case, repetition));
                }
            }
        }
    }
    let case_repetition_count = case_repetitions.len();
    let case_repetitions = Mutex::new(case_repetitions.into_iter());
    let case_results = Mutex::new(Vec::new());
    thread::scope(|scope| {
        for _ in 0..eval_options.parallel_cases {
            scope.spawn(|| {
                loop {
                    // Taken alone, so that the lock is not held while the case plays.
                    let next_case_repetition =
                        case_repetitions.lock().unwrap_or_else(|poison| poison.into_inner()).next();
                    let Some((model, eval_name, eval_case, repetition)) = next_case_repetition else {
                        break;
                    };
                    let platform = screenshots[&eval_case.turns[0].screenshot].platform;
                    let guidance_model_of = |memory: Memory| guidance_model(provider_keys, model, platform, memory);
                    let turn_results = play_case(&guidance_model_of, eval_case, screenshots, eval_options.votes);
                    let case_result = CaseResult {
                        model: model.clone(),
                        eval_name: eval_name.clone(),
                        case_name: eval_case.name.clone(),
                        repetition,
                        turn_results,
                    };
                    let mut case_results = case_results.lock().unwrap_or_else(|poison| poison.into_inner());
                    eprintln!(
                        "[{}/{case_repetition_count}] {model} {eval_name} {}: {}",
                        case_results.len() + 1,
                        eval_case.name,
                        case_result.failure().unwrap_or_else(|| "passed".to_string())
                    );
                    case_results.push(case_result);
                }
            });
        }
    });
    let mut case_results = case_results.into_inner().unwrap_or_else(|poison| poison.into_inner());
    // In a stable order for the report, whatever order the cases ended in.
    case_results.sort_by(|a, b| {
        (&a.model, &a.eval_name, &a.case_name, a.repetition).cmp(&(&b.model, &b.eval_name, &b.case_name, b.repetition))
    });
    case_results
}

/// The desktop app's own guidance model of `model`'s AI provider, with the
/// default instructions and the default provider options, the model aside:
/// the low reasoning level, without fast mode or priority inference. It
/// remembers in `memory`. With OpenAI, each case's end deletes its responses
/// at OpenAI on a thread of its own: those of the last cases stay if the run
/// exits first, until OpenAI deletes them after 30 days. The evals write them
/// down in the temporary directory, and never delete those left there.
fn guidance_model(
    provider_keys: &ProviderKeys,
    model: &str,
    platform: Platform,
    memory: Memory,
) -> Box<dyn GuidanceModel> {
    let desktop = match platform {
        Platform::Macos => Desktop::Macos,
        Platform::Linux => Desktop::Linux,
        Platform::Windows => Desktop::Windows,
    };
    let keyed_ai_provider = model_provider(model);
    let provider_key = provider_keys.provider_key(keyed_ai_provider).to_string();
    match keyed_ai_provider {
        KeyedAiProvider::OpenAi => Box::new(OpenAiGuidanceModel::new(
            GuidanceEndpoint::OpenAi(OpenAiResponses::new(
                provider_key,
                model.to_string(),
                ReasoningEffort::Low,
                false,
            )),
            desktop,
            GuidanceInstructions::DEFAULT.to_string(),
            memory,
            ResponsesAwaitingDeletion::new(
                std::env::temp_dir().join("cyrano-guidance-evals-responses-awaiting-deletion"),
            ),
        )),
        KeyedAiProvider::Gemini => Box::new(GeminiGuidanceModel::new(
            provider_key,
            model.to_string(),
            ThinkingLevel::Low,
            false,
            desktop,
            GuidanceInstructions::DEFAULT.to_string(),
            memory,
        )),
    }
}
