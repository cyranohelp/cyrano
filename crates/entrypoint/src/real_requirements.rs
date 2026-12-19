use std::sync::Arc;

use cyrano_ai_support_session::{
    GuidanceModel, Microphone, RequirementError, Requirements, SpeechRecognizer, SpeechSynthesizer,
};
use cyrano_cloud_client::CloudClient;
use cyrano_configuration::{
    AiProvider, Configuration, ConfigurationDirectory, KeyedAiProvider, ProviderKey, ReasoningLevel,
};
use cyrano_cpal_microphone::CpalMicrophone;
use cyrano_cpal_sound_effect_player::CpalSoundEffectPlayer;
use cyrano_gemini_guidance_model::{GeminiGuidanceModel, ThinkingLevel};
use cyrano_gemini_speech_recognizer::GeminiSpeechRecognizer;
use cyrano_gemini_speech_synthesizer::GeminiSpeechSynthesizer;
use cyrano_libwebrtc_helper_call_receiver::LibwebrtcHelperCallReceiver;
use cyrano_memory::Memory;
use cyrano_openai_guidance_model::{
    GuidanceEndpoint, OpenAiGuidanceModel, OpenAiResponses, ReasoningEffort, ResponsesAwaitingDeletion,
};
use cyrano_openai_speech_recognizer::{OpenAiSpeechRecognizer, TranscriptionEndpoint};
use cyrano_openai_speech_synthesizer::{OpenAiSpeechSynthesizer, SpeechEndpoint};
use cyrano_scripted_microphone::ScriptedMicrophone;
use cyrano_system_clock::SystemClock;

use crate::desktop::DESKTOP;
use crate::languages::cloud_language;
use crate::native_requirements::native_key_observer::native_key_observer;
use crate::native_requirements::native_pointer_observer::native_pointer_observer;
use crate::native_requirements::native_screen_capture::NativeScreenCapture;
use crate::native_requirements::native_update_installer::native_update_installer;
use crate::remote_support::configured_paired_helpers::ConfiguredPairedHelpers;
use crate::remote_support::relay_url::relay_url;

/// Set to any value, in a build with the feature `development-server-urls`,
/// it replaces the microphone with the scripted one, which records a moment
/// of silence. For the smoke test of the installed desktop app, which runs
/// where there is no microphone: the fake server, in OpenAI's place, hears a
/// fixed request in any audio. A release ignores it.
const SCRIPTED_MICROPHONE_VARIABLE: &str = "CYRANO_SCRIPTED_MICROPHONE";

/// The requirements that the AI provider implements.
struct AiProviderRequirements {
    guidance_model: Box<dyn GuidanceModel>,
    speech_recognizer: Box<dyn SpeechRecognizer>,
    speech_synthesizer: Box<dyn SpeechSynthesizer>,
}

/// The real requirements: the guidance model, the speech recognizer and the
/// speech synthesizer of the configured AI provider, this computer's
/// devices, and the helpers of the helpers file of `configuration_directory`.
pub(crate) fn real_requirements(
    configuration: &Configuration,
    cloud_client: &Arc<CloudClient>,
    configuration_directory: &ConfigurationDirectory,
) -> Result<Requirements, RequirementError> {
    let ai_provider_requirements = ai_provider_requirements(configuration, cloud_client, configuration_directory);
    let native_screen_capture = NativeScreenCapture::of_this_system(configuration_directory)?;
    Ok(Requirements {
        guidance_model: ai_provider_requirements.guidance_model,
        microphone: microphone(),
        speech_recognizer: ai_provider_requirements.speech_recognizer,
        speech_synthesizer: configuration.read_aloud.then_some(ai_provider_requirements.speech_synthesizer),
        sound_effect_player: Box::new(CpalSoundEffectPlayer::new()),
        screen_capturer: native_screen_capture.screen_capturer,
        pointer_observer: native_pointer_observer()?,
        key_observer: native_key_observer(),
        clock: Box::new(SystemClock::new()),
        helper_call_receiver: Box::new(LibwebrtcHelperCallReceiver::new(
            Arc::new(ConfiguredPairedHelpers::new(configuration_directory.helpers_file())),
            relay_url(Some(configuration.relay_url.clone())).map_err(RequirementError::new)?.into(),
            native_screen_capture.screen_video_source,
        )),
        update_installer: native_update_installer(configuration.update_installation),
    })
}

fn ai_provider_requirements(
    configuration: &Configuration,
    cloud_client: &Arc<CloudClient>,
    configuration_directory: &ConfigurationDirectory,
) -> AiProviderRequirements {
    let memory = Memory::new(
        configuration.memory_directory.clone(),
        configuration.memory_period.duration(),
        configuration.memory_keeps_conversations,
    );
    let responses_awaiting_deletion =
        ResponsesAwaitingDeletion::new(configuration_directory.responses_awaiting_deletion_directory());
    // When the desktop app starts, as after each AI support session: it also
    // forgets the conversations kept before, while it keeps none.
    memory.forget_expired_in_background();
    let openai_requirements = |guidance_endpoint, transcription_endpoint, speech_endpoint| AiProviderRequirements {
        guidance_model: Box::new(OpenAiGuidanceModel::new(
            guidance_endpoint,
            DESKTOP,
            configuration.guidance_instructions.clone(),
            memory.clone(),
            responses_awaiting_deletion.clone(),
        )),
        speech_recognizer: Box::new(OpenAiSpeechRecognizer::new(transcription_endpoint)),
        speech_synthesizer: Box::new(OpenAiSpeechSynthesizer::new(speech_endpoint)),
    };
    match configuration.ai_provider {
        AiProvider::Cyrano => openai_requirements(
            GuidanceEndpoint::Cyrano(Arc::clone(cloud_client)),
            TranscriptionEndpoint::Cyrano {
                cloud_client: Arc::clone(cloud_client),
                language: cloud_language(configuration.language),
            },
            SpeechEndpoint::Cyrano { cloud_client: Arc::clone(cloud_client) },
        ),
        AiProvider::OpenAi => {
            let provider_key = provider_key(KeyedAiProvider::OpenAi);
            let openai_options = &configuration.openai_options;
            openai_requirements(
                GuidanceEndpoint::OpenAi(OpenAiResponses::new(
                    provider_key.clone(),
                    openai_options.guidance_model.clone(),
                    reasoning_effort(openai_options.reasoning_level),
                    openai_options.fast_mode,
                )),
                TranscriptionEndpoint::OpenAi {
                    provider_key: provider_key.clone(),
                    transcription_model: openai_options.transcription_model.clone(),
                },
                SpeechEndpoint::OpenAi {
                    provider_key,
                    speech_model: openai_options.speech_model.clone(),
                    voice: openai_options.voice.name().to_string(),
                },
            )
        }
        AiProvider::Gemini => {
            let provider_key = provider_key(KeyedAiProvider::Gemini);
            let gemini_options = &configuration.gemini_options;
            AiProviderRequirements {
                guidance_model: Box::new(GeminiGuidanceModel::new(
                    provider_key.clone(),
                    gemini_options.guidance_model.clone(),
                    thinking_level(gemini_options.reasoning_level),
                    gemini_options.priority_inference,
                    DESKTOP,
                    configuration.guidance_instructions.clone(),
                    memory.clone(),
                )),
                speech_recognizer: Box::new(GeminiSpeechRecognizer::new(
                    provider_key.clone(),
                    gemini_options.transcription_model.clone(),
                )),
                speech_synthesizer: Box::new(GeminiSpeechSynthesizer::new(
                    provider_key,
                    gemini_options.speech_model.clone(),
                    gemini_options.voice.name().to_string(),
                )),
            }
        }
    }
}

/// OpenAI's reasoning effort of `reasoning_level`.
fn reasoning_effort(reasoning_level: ReasoningLevel) -> ReasoningEffort {
    match reasoning_level {
        // OpenAI's models since GPT-5.1, the default guidance model's
        // included, have replaced `minimal` with `none`, and refuse `minimal`.
        ReasoningLevel::Minimal => ReasoningEffort::None,
        ReasoningLevel::Low => ReasoningEffort::Low,
        ReasoningLevel::Medium => ReasoningEffort::Medium,
        ReasoningLevel::High => ReasoningEffort::High,
    }
}

/// Gemini's thinking level of `reasoning_level`.
fn thinking_level(reasoning_level: ReasoningLevel) -> ThinkingLevel {
    match reasoning_level {
        // Gemini's models of generation 4, the default guidance model's
        // included, think no less than at `LOW`, and refuse `MINIMAL`.
        ReasoningLevel::Minimal | ReasoningLevel::Low => ThinkingLevel::Low,
        ReasoningLevel::Medium => ThinkingLevel::Medium,
        ReasoningLevel::High => ThinkingLevel::High,
    }
}

/// The provider key of `keyed_ai_provider`. Without a readable key the
/// desktop app still starts, as it does for Cyrano without an account: the
/// provider refuses the empty key, and each AI support session says to check it.
pub(crate) fn provider_key(keyed_ai_provider: KeyedAiProvider) -> String {
    match ProviderKey::load(keyed_ai_provider) {
        Ok(provider_key) => provider_key.unwrap_or_default(),
        Err(error) => {
            eprintln!("cyrano: the provider key cannot be read: {error}");
            String::new()
        }
    }
}

/// The system's default input device, unless the environment sets
/// [`SCRIPTED_MICROPHONE_VARIABLE`].
fn microphone() -> Box<dyn Microphone> {
    if microphone_scripted() { Box::new(ScriptedMicrophone::new()) } else { Box::new(CpalMicrophone::new()) }
}

/// Whether, in a build with the feature `development-server-urls`, the
/// environment sets [`SCRIPTED_MICROPHONE_VARIABLE`]: the desktop app then
/// needs no permission for the microphone.
pub(crate) fn microphone_scripted() -> bool {
    cfg!(feature = "development-server-urls")
        && std::env::var_os(SCRIPTED_MICROPHONE_VARIABLE).is_some_and(|value| !value.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_minimal_reasoning_level_asks_openai_for_no_reasoning() {
        // Exercise
        let reasoning_effort = reasoning_effort(ReasoningLevel::Minimal);

        // Verify
        assert_eq!(reasoning_effort, ReasoningEffort::None);
    }

    #[test]
    fn the_minimal_reasoning_level_asks_gemini_for_low_thinking() {
        // Exercise
        let thinking_level = thinking_level(ReasoningLevel::Minimal);

        // Verify
        assert_eq!(thinking_level, ThinkingLevel::Low);
    }
}
