use cyrano_configuration::UpdateInstallation;
use eframe::egui::Ui;

use crate::settings_form::SettingsForm;
use crate::text::PreferencesPageText;
use crate::widgets::{FormLook, TileLook, choice_tiles, form_row};

const UPDATE_INSTALLATION_TILE_LOOK: TileLook = TileLook { bold: false, radio_button: true, centred: false };

/// On macOS, the row of how a newer release installs, its two choices side
/// by side, in the sizes of `form_look`, as the settings window and the setup
/// wizard show it: on Linux, apt installs it, whatever the configuration
/// says, and neither shows the row.
pub(crate) fn update_installation_row(
    ui: &mut Ui,
    form: &mut SettingsForm,
    saved_form: &SettingsForm,
    preferences_text: &PreferencesPageText,
    form_look: &FormLook,
) {
    if !cfg!(target_os = "macos") {
        return;
    }
    form_row(ui, form_look, preferences_text.update_installation_label, |ui| {
        choice_tiles(
            ui,
            &mut form.configuration_file.update_installation,
            saved_form.configuration_file.update_installation,
            &UpdateInstallation::ALL,
            |update_installation| match update_installation {
                UpdateInstallation::Automatic => preferences_text.automatic_updates.to_string(),
                UpdateInstallation::Ask => preferences_text.updates_asked_first.to_string(),
            },
            &UPDATE_INSTALLATION_TILE_LOOK,
        );
    });
}
