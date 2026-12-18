use cyrano_theme::SECONDARY_TEXT;
use eframe::egui::{Align, Label, Layout, RichText, Ui, vec2};

use crate::settings_theme::{BODY_SIZE, CONTROL_HEIGHT};
use crate::widgets::form_look::FormLook;

/// One row of a form: the label in the label column, centred on the first
/// control's line, and `add_field` in the rest of the width, its controls
/// stretched across it.
pub(crate) fn form_row(ui: &mut Ui, form_look: &FormLook, label: &str, add_field: impl FnOnce(&mut Ui)) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = form_look.label_gap;
        let label_size = vec2(form_look.label_column_width, CONTROL_HEIGHT);
        ui.allocate_ui_with_layout(label_size, Layout::left_to_right(Align::Center), |ui| {
            ui.set_min_size(label_size);
            ui.add(Label::new(RichText::new(label).size(BODY_SIZE).color(SECONDARY_TEXT)).wrap());
        });
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 10.0;
            ui.set_width(ui.available_width());
            add_field(ui);
        });
    });
}
