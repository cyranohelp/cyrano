use eframe::egui::Ui;

use crate::settings_theme::{SETTINGS_FIELD_LOOK, SETTINGS_FORM_LOOK};
use crate::text::TextFieldMenuText;
use crate::widgets::{form_row, single_line_edit, text_field_with_menu};

/// The row of a model's field, labelled `label`, which shows `default_model`
/// while it is blank.
pub(crate) fn model_row(
    ui: &mut Ui,
    label: &str,
    model: &mut Option<String>,
    default_model: &str,
    text_field_menu_text: &TextFieldMenuText,
) {
    form_row(ui, &SETTINGS_FORM_LOOK, label, |ui| {
        let model_edit =
            single_line_edit(ui, model.get_or_insert_default(), &SETTINGS_FIELD_LOOK).hint_text(default_model);
        text_field_with_menu(ui, model_edit, false, text_field_menu_text);
    });
    // The file leaves out a blank model, which is the default.
    if model.as_deref().is_some_and(|model| model.trim().is_empty()) {
        *model = None;
    }
}
