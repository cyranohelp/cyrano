use eframe::egui::{ComboBox, Ui};

use crate::widgets::menu_style::menu_style;

/// One of a closed set of values. `None` means the default, which `all`
/// lists like any other value. Choosing the value of `saved_value` again
/// restores `saved_value` itself, `None` included, so that the form has no
/// change to save and the file keeps following the default. The window's
/// style makes it a field's height, with a field's corners.
pub(crate) fn choice_field<Choice: Copy + Default + PartialEq>(
    ui: &mut Ui,
    id_salt: &str,
    value: &mut Option<Choice>,
    saved_value: Option<Choice>,
    all: &[Choice],
    name: impl Fn(Choice) -> String,
) {
    let current_choice = value.unwrap_or_default();
    ComboBox::from_id_salt(id_salt).selected_text(name(current_choice)).width(ui.available_width()).show_ui(ui, |ui| {
        menu_style(ui);
        for choice in all {
            if ui.selectable_label(*choice == current_choice, name(*choice)).clicked() {
                *value = if *choice == saved_value.unwrap_or_default() { saved_value } else { Some(*choice) };
            }
        }
    });
}
