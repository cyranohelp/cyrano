use cyrano_theme::Typeface;
use eframe::egui::{Align2, Margin, TextEdit, Ui};

use crate::widgets::field_look::FieldLook;

/// A one-line text field as `field_look` says, across the width it is given.
pub(crate) fn single_line_edit<'text>(ui: &Ui, text: &'text mut String, field_look: &FieldLook) -> TextEdit<'text> {
    let font_id = Typeface::regular(field_look.font_size);
    // egui sizes a text field by its text and margins, and takes only the
    // width of a minimum size: the margins make it as tall as the look says.
    let row_height = ui.fonts_mut(|fonts| fonts.row_height(&font_id));
    let vertical_margin = ((field_look.height - row_height) / 2.0).round().max(0.0) as i8;
    TextEdit::singleline(text)
        .font(font_id)
        .margin(Margin::symmetric(field_look.horizontal_margin, vertical_margin))
        .align(Align2::LEFT_CENTER)
        .desired_width(f32::INFINITY)
}
