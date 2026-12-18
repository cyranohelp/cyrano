use eframe::egui::Ui;

use crate::settings_form::SettingsForm;
use crate::text::PreferencesPageText;
use crate::widgets::{FormLook, form_row, switch};

/// The row of the switch with which the desktop app plays its sound effects,
/// in the sizes of `form_look`.
pub(crate) fn sound_effects_row(
    ui: &mut Ui,
    form: &mut SettingsForm,
    saved_form: &SettingsForm,
    preferences_text: &PreferencesPageText,
    form_look: &FormLook,
) {
    form_row(ui, form_look, preferences_text.sound_effects_label, |ui| {
        let mut sound_effects = form.configuration_file.sound_effects.unwrap_or(true);
        if switch(ui, &mut sound_effects, preferences_text.sound_effects_switch) {
            let saved_sound_effects = saved_form.configuration_file.sound_effects;
            // Going back to the saved value restores what the file had.
            // Otherwise on, the default, is left out of the file.
            form.configuration_file.sound_effects = if sound_effects == saved_sound_effects.unwrap_or(true) {
                saved_sound_effects
            } else {
                (!sound_effects).then_some(false)
            };
        }
    });
}
