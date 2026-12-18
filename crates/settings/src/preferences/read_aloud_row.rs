use eframe::egui::Ui;

use crate::settings_form::SettingsForm;
use crate::text::PreferencesPageText;
use crate::widgets::{FormLook, form_row, switch};

/// The row of the switch with which the desktop app reads its steps and
/// messages aloud, in the sizes of `form_look`, as the settings window and
/// the setup wizard show it.
pub(crate) fn read_aloud_row(
    ui: &mut Ui,
    form: &mut SettingsForm,
    saved_form: &SettingsForm,
    preferences_text: &PreferencesPageText,
    form_look: &FormLook,
) {
    form_row(ui, form_look, preferences_text.read_aloud_label, |ui| {
        let mut read_aloud = form.configuration_file.read_aloud.unwrap_or(true);
        if switch(ui, &mut read_aloud, preferences_text.read_aloud_switch) {
            let saved_read_aloud = saved_form.configuration_file.read_aloud;
            // Going back to the saved value restores what the file had.
            // Otherwise on, the default, is left out of the file.
            form.configuration_file.read_aloud = if read_aloud == saved_read_aloud.unwrap_or(true) {
                saved_read_aloud
            } else {
                (!read_aloud).then_some(false)
            };
        }
    });
}
