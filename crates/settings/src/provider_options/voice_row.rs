use eframe::egui::{Align, Layout, Ui, vec2};

use crate::settings_theme::{CONTROL_HEIGHT, SETTINGS_FORM_LOOK};
use crate::text::ProviderOptionsText;
use crate::widgets::{choice_field, form_row};

/// Between the menu and the button beside it.
const BUTTON_GAP: f32 = 12.0;

/// The row of the menu of `all` the voices of an AI provider, each shown by
/// its AI provider's name of it, `provider_voice_name`, the default
/// marked so, and beside it what `add_listen_button` adds.
pub(crate) fn voice_row<Voice: Copy + Default + PartialEq>(
    ui: &mut Ui,
    voice: &mut Option<Voice>,
    saved_voice: Option<Voice>,
    all: &[Voice],
    provider_voice_name: fn(Voice) -> &'static str,
    provider_options_text: &ProviderOptionsText,
    add_listen_button: impl FnOnce(&mut Ui),
) {
    form_row(ui, &SETTINGS_FORM_LOOK, provider_options_text.voice_label, |ui| {
        let row_size = vec2(ui.available_width(), CONTROL_HEIGHT);
        ui.allocate_ui_with_layout(row_size, Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = BUTTON_GAP;
            add_listen_button(ui);
            choice_field(ui, "voice", voice, saved_voice, all, |listed_voice| {
                let name = shown_voice_name(provider_voice_name(listed_voice));
                if listed_voice == Voice::default() {
                    provider_options_text.default_voice_template.replace("{voice}", &name)
                } else {
                    name
                }
            });
        });
    });
}

/// The AI provider's name of a voice, as a name starts: with a capital.
fn shown_voice_name(provider_voice_name: &str) -> String {
    let mut characters = provider_voice_name.chars();
    match characters.next() {
        Some(first_character) => first_character.to_uppercase().chain(characters).collect(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_voice_named_in_lower_case_is_shown_with_a_capital() {
        // Exercise and verify
        assert_eq!(shown_voice_name("echo"), "Echo");
    }

    #[test]
    fn a_voice_named_with_a_capital_is_shown_as_named() {
        // Exercise and verify
        assert_eq!(shown_voice_name("Puck"), "Puck");
    }
}
