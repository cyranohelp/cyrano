use std::sync::Mutex;
use std::thread;

use cyrano_ai_support_session::SpeechRecognizer;
use cyrano_configuration::KeyedAiProvider;
use cyrano_gemini_speech_recognizer::GeminiSpeechRecognizer;
use cyrano_openai_speech_recognizer::{OpenAiSpeechRecognizer, TranscriptionEndpoint};

use crate::clip::Clip;
use crate::clip_result::ClipResult;
use crate::eval_options::EvalOptions;
use crate::provider_keys::{ProviderKeys, model_provider};
use crate::stream_clip::stream_clip;

/// Streams every clip through every model, as many times as the options
/// ask, several at once, and prints each result as it comes.
pub(crate) fn run_evals(eval_options: &EvalOptions, provider_keys: &ProviderKeys, clips: &[Clip]) -> Vec<ClipResult> {
    let mut clip_repetitions = Vec::new();
    for model in &eval_options.models {
        for clip in clips {
            for repetition in 1..=eval_options.repetitions {
                clip_repetitions.push((model, clip, repetition));
            }
        }
    }
    let clip_repetition_count = clip_repetitions.len();
    let clip_repetitions = Mutex::new(clip_repetitions.into_iter());
    let clip_results = Mutex::new(Vec::new());
    thread::scope(|scope| {
        for _ in 0..eval_options.parallel_clips {
            scope.spawn(|| {
                loop {
                    // Taken alone, so that the lock is not held while the clip streams.
                    let next_clip_repetition =
                        clip_repetitions.lock().unwrap_or_else(|poison| poison.into_inner()).next();
                    let Some((model, clip, repetition)) = next_clip_repetition else {
                        break;
                    };
                    let speech_recognizer = speech_recognizer(provider_keys, model);
                    let streamed_clip = stream_clip(speech_recognizer.as_ref(), clip);
                    let clip_result = ClipResult {
                        model: model.clone(),
                        clip_name: clip.name.clone(),
                        language: clip.language,
                        repetition,
                        transcript: streamed_clip.transcript,
                        latency: streamed_clip.latency,
                        streamed_seconds: streamed_clip.streamed_seconds,
                    };
                    let mut clip_results = clip_results.lock().unwrap_or_else(|poison| poison.into_inner());
                    eprintln!(
                        "[{}/{clip_repetition_count}] {model} {}: {}",
                        clip_results.len() + 1,
                        clip.name,
                        match &clip_result.transcript {
                            Ok(transcript) => format!("\"{transcript}\""),
                            Err(error) => format!("error: {error}"),
                        }
                    );
                    clip_results.push(clip_result);
                }
            });
        }
    });
    let mut clip_results = clip_results.into_inner().unwrap_or_else(|poison| poison.into_inner());
    // In a stable order for the report, whatever order the clips ended in.
    clip_results.sort_by(|a, b| (&a.model, &a.clip_name, a.repetition).cmp(&(&b.model, &b.clip_name, b.repetition)));
    clip_results
}

/// The desktop app's own speech recognizer of `model`'s AI provider, with
/// `model` transcribing.
fn speech_recognizer(provider_keys: &ProviderKeys, model: &str) -> Box<dyn SpeechRecognizer> {
    let keyed_ai_provider = model_provider(model);
    let provider_key = provider_keys.provider_key(keyed_ai_provider).to_string();
    match keyed_ai_provider {
        KeyedAiProvider::OpenAi => Box::new(OpenAiSpeechRecognizer::new(TranscriptionEndpoint::OpenAi {
            provider_key,
            transcription_model: model.to_string(),
        })),
        KeyedAiProvider::Gemini => Box::new(GeminiSpeechRecognizer::new(provider_key, model.to_string())),
    }
}
