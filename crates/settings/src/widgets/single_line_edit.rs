use cyrano_theme::Typeface;
use eframe::egui::{Align2, Margin, TextEdit, Ui};

use crate::widgets::field_look::FieldLook;

/// A one-line text field as `field_look` says, across the width it is given.
pub(crate) fn single_line_edit<'text>(ui: &Ui, text: &'text mut String, field_look: &FieldLook) -> TextEdit<'text> {
    single_line_edit_with_end_room(ui, text, field_look, field_look.horizontal_margin)
}

/// A one-line text field as `field_look` says, whose text stops
/// `end_margin` before its right edge, which leaves room for a button
/// inside it.
pub(crate) fn single_line_edit_with_end_room<'text>(
    ui: &Ui,
    text: &'text mut String,
    field_look: &FieldLook,
    end_margin: i8,
) -> TextEdit<'text> {
    let font_id = Typeface::regular(field_look.font_size);
    // egui sizes a text field by its text and margins, and takes only the
    // width of a minimum size: the margins make it as tall as the look says.
    let row_height = ui.fonts_mut(|fonts| fonts.row_height(&font_id));
    let vertical_margin = ((field_look.height - row_height) / 2.0).round().max(0.0) as i8;
    let margin =
        Margin { left: field_look.horizontal_margin, right: end_margin, top: vertical_margin, bottom: vertical_margin };
    TextEdit::singleline(text).font(font_id).margin(margin).align(Align2::LEFT_CENTER).desired_width(f32::INFINITY)
}
