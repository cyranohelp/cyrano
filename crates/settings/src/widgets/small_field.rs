use eframe::egui::{CornerRadius, Response, TextEdit, Ui};

use crate::settings_theme::{SMALL_FIELD_LOOK, SMALL_RADIUS};
use crate::text::TextFieldMenuText;
use crate::widgets::single_line_edit::single_line_edit;
use crate::widgets::text_field_with_menu::text_field_with_menu;

/// The design system's S field, the one beside S buttons, as tall as they
/// are: a one-line field of `text` with the S corners, its border raised at
/// rest, the outline's under the pointer, and yellow with the focus, as the
/// window's style draws it. `configure` adds what the field needs besides,
/// such as its hint. A secondary click opens its menu, in the words of
/// `text_field_menu_text`.
pub(crate) fn small_field<'text>(
    ui: &mut Ui,
    text: &'text mut String,
    configure: impl FnOnce(TextEdit<'text>) -> TextEdit<'text>,
    text_field_menu_text: &TextFieldMenuText,
) -> Response {
    ui.scope(|ui| {
        let widgets = &mut ui.visuals_mut().widgets;
        for widget_visuals in [&mut widgets.inactive, &mut widgets.hovered, &mut widgets.active] {
            widget_visuals.corner_radius = CornerRadius::same(SMALL_RADIUS);
        }
        let text_edit = configure(single_line_edit(ui, text, &SMALL_FIELD_LOOK));
        text_field_with_menu(ui, text_edit, false, text_field_menu_text)
    })
    .inner
}
