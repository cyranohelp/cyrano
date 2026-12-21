mod english;
mod french;
mod german;
mod italian;
mod lithuanian;
mod polish;
mod portuguese;
mod spanish;

pub(crate) use english::ENGLISH;
pub(crate) use french::FRENCH;
pub(crate) use german::GERMAN;
pub(crate) use italian::ITALIAN;
pub(crate) use lithuanian::LITHUANIAN;
pub(crate) use polish::POLISH;
pub(crate) use portuguese::PORTUGUESE;
pub(crate) use spanish::SPANISH;

/// The AI provider page's provider options: those of OpenAI or Gemini,
/// under the provider key.
pub(crate) struct ProviderOptionsText {
    pub(crate) heading: &'static str,
    pub(crate) guidance_model_label: &'static str,
    /// The button that opens the guidance model's menu, which names it.
    pub(crate) model_menu_button: &'static str,
    /// The titles of the menu's figures, as the benchmarks page titles its
    /// columns.
    pub(crate) correctness_column: &'static str,
    pub(crate) time_column: &'static str,
    pub(crate) cost_column: &'static str,
    /// The link to the benchmarks page, under the guidance model's field.
    pub(crate) best_model_link: &'static str,
    /// Under the guidance model's field, when the benchmark does not list its
    /// model.
    pub(crate) not_benchmarked_note: &'static str,
    pub(crate) reasoning_level_label: &'static str,
    pub(crate) reasoning_level_minimal: &'static str,
    pub(crate) reasoning_level_low: &'static str,
    pub(crate) reasoning_level_medium: &'static str,
    pub(crate) reasoning_level_high: &'static str,
    pub(crate) reasoning_level_note: &'static str,
    pub(crate) speed_label: &'static str,
    /// OpenAI's fast mode, named as OpenAI names it in the language.
    pub(crate) fast_mode_switch: &'static str,
    pub(crate) fast_mode_note: &'static str,
    /// Gemini's priority inference, named as Gemini names it in the language.
    pub(crate) priority_inference_switch: &'static str,
    pub(crate) priority_inference_note: &'static str,
    pub(crate) transcription_model_label: &'static str,
    pub(crate) speech_model_label: &'static str,
    pub(crate) voice_label: &'static str,
    /// The default voice's name replaces `{voice}`.
    pub(crate) default_voice_template: &'static str,
    /// The button that reads `voice_sample_sentence` aloud in the chosen
    /// voice, and what it says while it reads.
    pub(crate) listen: &'static str,
    pub(crate) reading: &'static str,
    pub(crate) voice_sample_sentence: &'static str,
}
