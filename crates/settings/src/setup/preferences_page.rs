use cyrano_configuration::Shortcut;
use eframe::egui::Ui;

use crate::preferences::read_aloud_row::read_aloud_row;
use crate::preferences::shortcut_mode_row::shortcut_mode_row;
use crate::preferences::update_installation_row::update_installation_row;
use crate::setup::setup_app::SetupApp;
use crate::text::SettingsText;
use crate::widgets::{FormLook, ShortcutFieldText, form_row, shortcut_field};

/// The preferences' form, narrower than the settings window's.
const SETUP_FORM_LOOK: FormLook = FormLook {
    label_column_width: 128.0,
    label_gap: 16.0,
    row_gap: 16.0,
    key_cap_height: 34.0,
    key_cap_min_width: 52.0,
};

impl SetupApp {
    /// The shortcut that asks for help, its mode, reading aloud and, on
    /// macOS, how updates install: the settings window adds the language,
    /// the sound effects and start at login, and says more
    /// under the shortcut. Here no note says to hold fn on a MacBook, which
    /// the first try says, and no desktop app has registered the shortcut
    /// yet.
    ///
    /// Under Wayland, where the desktop portal's permissions are asked,
    /// only the mode and reading aloud: GNOME binds the shortcut in its
    /// dialog, on the page of its dialogs, and keeps the trigger chosen
    /// there, which only its Settings change. The shortcut's row would only
    /// show what it bound, so it is left out, whatever the dialog
    /// answered, as when the wizard opens again on this page and has not
    /// asked.
    pub(crate) fn preferences_page(&mut self, ui: &mut Ui, text: &SettingsText) {
        let preferences_text = text.preferences;
        let shortcut_editable = self.portal_permissions.is_none();
        let shortcut_field_text = ShortcutFieldText {
            click_to_change: preferences_text.shortcut_click_to_change,
            press_new_key: preferences_text.shortcut_press_new_key,
            special_key_names: &preferences_text.special_key_names,
        };
        ui.spacing_mut().item_spacing.y = SETUP_FORM_LOOK.row_gap;
        if shortcut_editable {
            form_row(ui, &SETUP_FORM_LOOK, preferences_text.shortcut_label, |ui| {
                let shortcut = &mut self.form.shortcut;
                shortcut_field(ui, "shortcut", shortcut, Shortcut::DEFAULT, &shortcut_field_text, &SETUP_FORM_LOOK);
            });
        }
        shortcut_mode_row(ui, &mut self.form, &self.saved_form, preferences_text, &SETUP_FORM_LOOK);
        read_aloud_row(ui, &mut self.form, &self.saved_form, preferences_text, &SETUP_FORM_LOOK);
        update_installation_row(ui, &mut self.form, &self.saved_form, preferences_text, &SETUP_FORM_LOOK);
    }
}
