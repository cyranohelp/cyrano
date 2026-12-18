use cyrano_configuration::ShortcutMode;
use eframe::egui::Ui;

use crate::settings_form::SettingsForm;
use crate::text::PreferencesPageText;
use crate::widgets::{FormLook, TileLook, choice_tiles, form_row};

const SHORTCUT_MODE_TILE_LOOK: TileLook = TileLook { bold: false, radio_button: true, centred: false };

/// The row of the shortcut's mode, its two choices side by side, in the
/// sizes of `form_look`, as the settings window and the setup wizard show
/// it.
pub(crate) fn shortcut_mode_row(
    ui: &mut Ui,
    form: &mut SettingsForm,
    saved_form: &SettingsForm,
    preferences_text: &PreferencesPageText,
    form_look: &FormLook,
) {
    form_row(ui, form_look, preferences_text.shortcut_mode_label, |ui| {
        choice_tiles(
            ui,
            &mut form.configuration_file.shortcut_mode,
            saved_form.configuration_file.shortcut_mode,
            &ShortcutMode::ALL,
            |shortcut_mode| match shortcut_mode {
                ShortcutMode::PushToTalk => preferences_text.push_to_talk.to_string(),
                ShortcutMode::PressTwice => preferences_text.press_twice.to_string(),
            },
            &SHORTCUT_MODE_TILE_LOOK,
        );
    });
}
