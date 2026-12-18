use eframe::egui::Ui;

use crate::preferences::preference_fields::preference_fields;
use crate::settings_app::SettingsApp;
use crate::settings_theme::SETTINGS_FORM_LOOK;
use crate::text::SettingsText;

impl SettingsApp {
    pub(crate) fn preferences_page(&mut self, ui: &mut Ui, text: &SettingsText) {
        preference_fields(
            ui,
            &mut self.form,
            &self.saved_form,
            self.unregistered_shortcut,
            &self.bound_triggers,
            text.preferences,
            &SETTINGS_FORM_LOOK,
        );
    }
}
