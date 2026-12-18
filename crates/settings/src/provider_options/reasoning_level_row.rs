use cyrano_configuration::ReasoningLevel;
use eframe::egui::Ui;

use crate::settings_theme::SETTINGS_FORM_LOOK;
use crate::text::ProviderOptionsText;
use crate::widgets::{TileLook, choice_tiles, form_row, note};

const REASONING_LEVEL_TILE_LOOK: TileLook = TileLook { bold: false, radio_button: false, centred: true };

/// The row of the reasoning level's tiles, as the memory period's, and the
/// note that says what a higher one costs.
pub(crate) fn reasoning_level_row(
    ui: &mut Ui,
    reasoning_level: &mut Option<ReasoningLevel>,
    saved_reasoning_level: Option<ReasoningLevel>,
    provider_options_text: &ProviderOptionsText,
) {
    form_row(ui, &SETTINGS_FORM_LOOK, provider_options_text.reasoning_level_label, |ui| {
        choice_tiles(
            ui,
            reasoning_level,
            saved_reasoning_level,
            &ReasoningLevel::ALL,
            |reasoning_level| reasoning_level_name(reasoning_level, provider_options_text).to_string(),
            &REASONING_LEVEL_TILE_LOOK,
        );
        note(ui, provider_options_text.reasoning_level_note);
    });
}

fn reasoning_level_name(reasoning_level: ReasoningLevel, provider_options_text: &ProviderOptionsText) -> &'static str {
    match reasoning_level {
        ReasoningLevel::Minimal => provider_options_text.reasoning_level_minimal,
        ReasoningLevel::Low => provider_options_text.reasoning_level_low,
        ReasoningLevel::Medium => provider_options_text.reasoning_level_medium,
        ReasoningLevel::High => provider_options_text.reasoning_level_high,
    }
}
