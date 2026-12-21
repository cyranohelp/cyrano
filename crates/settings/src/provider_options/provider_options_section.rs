use cyrano_configuration::{GeminiOptions, GeminiVoice, KeyedAiProvider, Language, OpenAiOptions, OpenAiVoice};
use cyrano_theme::{TEXT, Typeface};
use eframe::egui::{Label, RichText, Ui};

use crate::provider_options::guidance_model::guidance_model_row::guidance_model_row;
use crate::provider_options::guidance_model::model_menu_benchmark::ModelMenuBenchmark;
use crate::provider_options::model_row::model_row;
use crate::provider_options::reasoning_level_row::reasoning_level_row;
use crate::provider_options::speed_row::speed_row;
use crate::provider_options::voice_row::voice_row;
use crate::provider_options::voice_sample_state::VoiceSampleState;
use crate::settings_form::SettingsForm;
use crate::settings_theme::BODY_SIZE;
use crate::text::{ProviderOptionsText, SettingsText};
use crate::widgets::{ButtonLook, LineIcon, settings_button_with_icon};
use crate::{SampledVoice, VoiceSample};

/// Above the heading, besides the gap between rows, as the canvas draws it.
const HEADING_SPACE: f32 = 6.0;

/// Under their heading, the provider options of `keyed_ai_provider`, each
/// AI provider's its own: the guidance model, with the menu of the
/// benchmarked models and the link to the benchmarks page, the reasoning
/// level, its faster answers, the transcription model, the speech model and
/// the voice, which a voice sample reads aloud, in the window's `language`.
pub(crate) fn provider_options_section(
    ui: &mut Ui,
    form: &mut SettingsForm,
    saved_form: &SettingsForm,
    voice_sample_state: &mut VoiceSampleState,
    keyed_ai_provider: KeyedAiProvider,
    text: &SettingsText,
    language: Language,
) {
    ui.add_space(HEADING_SPACE);
    ui.add(Label::new(RichText::new(text.provider_options.heading).font(Typeface::bold(BODY_SIZE)).color(TEXT)).wrap());
    // The key in the field, saved or not, which a voice sample needs.
    let provider_key = form
        .provider_key_field(keyed_ai_provider)
        .provider_key
        .as_deref()
        .map(str::trim)
        .filter(|provider_key| !provider_key.is_empty())
        .map(str::to_string);
    let provider_options_text = text.provider_options;
    let configuration_file = &mut form.configuration_file;
    let saved_configuration_file = &saved_form.configuration_file;
    match keyed_ai_provider {
        KeyedAiProvider::OpenAi => {
            let openai_options = OpenAiOptions::of_file(configuration_file);
            let voice_sample = provider_key.map(|provider_key| VoiceSample {
                provider_key,
                sampled_voice: SampledVoice::OpenAi {
                    speech_model: openai_options.speech_model,
                    voice: openai_options.voice,
                },
                sentence: provider_options_text.voice_sample_sentence,
                language,
            });
            guidance_model_row(
                ui,
                &mut configuration_file.openai_guidance_model,
                OpenAiOptions::DEFAULT_GUIDANCE_MODEL,
                KeyedAiProvider::OpenAi,
                ModelMenuBenchmark::embedded(),
                text,
                language,
            );
            reasoning_level_row(
                ui,
                &mut configuration_file.openai_reasoning_level,
                saved_configuration_file.openai_reasoning_level,
                provider_options_text,
            );
            speed_row(
                ui,
                provider_options_text.speed_label,
                &mut configuration_file.openai_fast_mode,
                saved_configuration_file.openai_fast_mode,
                provider_options_text.fast_mode_switch,
                provider_options_text.fast_mode_note,
            );
            model_row(
                ui,
                provider_options_text.transcription_model_label,
                &mut configuration_file.openai_transcription_model,
                OpenAiOptions::DEFAULT_TRANSCRIPTION_MODEL,
                text.text_field_menu,
            );
            model_row(
                ui,
                provider_options_text.speech_model_label,
                &mut configuration_file.openai_speech_model,
                OpenAiOptions::DEFAULT_SPEECH_MODEL,
                text.text_field_menu,
            );
            voice_row(
                ui,
                &mut configuration_file.openai_voice,
                saved_configuration_file.openai_voice,
                &OpenAiVoice::ALL,
                OpenAiVoice::name,
                provider_options_text,
                |ui| listen_button(ui, voice_sample_state, voice_sample, provider_options_text),
            );
        }
        KeyedAiProvider::Gemini => {
            let gemini_options = GeminiOptions::of_file(configuration_file);
            let voice_sample = provider_key.map(|provider_key| VoiceSample {
                provider_key,
                sampled_voice: SampledVoice::Gemini {
                    speech_model: gemini_options.speech_model,
                    voice: gemini_options.voice,
                },
                sentence: provider_options_text.voice_sample_sentence,
                language,
            });
            guidance_model_row(
                ui,
                &mut configuration_file.gemini_guidance_model,
                GeminiOptions::DEFAULT_GUIDANCE_MODEL,
                KeyedAiProvider::Gemini,
                ModelMenuBenchmark::embedded(),
                text,
                language,
            );
            reasoning_level_row(
                ui,
                &mut configuration_file.gemini_reasoning_level,
                saved_configuration_file.gemini_reasoning_level,
                provider_options_text,
            );
            speed_row(
                ui,
                provider_options_text.speed_label,
                &mut configuration_file.gemini_priority_inference,
                saved_configuration_file.gemini_priority_inference,
                provider_options_text.priority_inference_switch,
                provider_options_text.priority_inference_note,
            );
            model_row(
                ui,
                provider_options_text.transcription_model_label,
                &mut configuration_file.gemini_transcription_model,
                GeminiOptions::DEFAULT_TRANSCRIPTION_MODEL,
                text.text_field_menu,
            );
            model_row(
                ui,
                provider_options_text.speech_model_label,
                &mut configuration_file.gemini_speech_model,
                GeminiOptions::DEFAULT_SPEECH_MODEL,
                text.text_field_menu,
            );
            voice_row(
                ui,
                &mut configuration_file.gemini_voice,
                saved_configuration_file.gemini_voice,
                &GeminiVoice::ALL,
                GeminiVoice::name,
                provider_options_text,
                |ui| listen_button(ui, voice_sample_state, voice_sample, provider_options_text),
            );
        }
    }
}

/// The button that reads `voice_sample` aloud, and waits, disabled, while
/// one is read. Without a key in the field there is no voice sample to read,
/// and it is disabled too.
fn listen_button(
    ui: &mut Ui,
    voice_sample_state: &mut VoiceSampleState,
    voice_sample: Option<VoiceSample>,
    provider_options_text: &ProviderOptionsText,
) {
    let reading = voice_sample_state.is_reading();
    let label = if reading { provider_options_text.reading } else { provider_options_text.listen };
    let enabled = !reading && voice_sample.is_some();
    if settings_button_with_icon(ui, label, ButtonLook::Secondary, enabled, LineIcon::Speaker).clicked()
        && let Some(voice_sample) = voice_sample
    {
        voice_sample_state.read_aloud(ui.ctx(), voice_sample);
    }
}
