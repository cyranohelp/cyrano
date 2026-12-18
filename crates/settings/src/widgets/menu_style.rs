use eframe::egui::{CornerRadius, Stroke, Ui};

/// Packs a menu, of a combo box or of a text field, tighter than the form, as
/// its items are a list, not fields, and keeps each item's text still when
/// hovered.
pub(crate) fn menu_style(ui: &mut Ui) {
    let spacing = ui.spacing_mut();
    spacing.item_spacing.y = 2.0;
    spacing.interact_size.y = 40.0;
    let widgets = &mut ui.visuals_mut().widgets;
    // egui draws a menu item at rest without its outline but still takes
    // the outline's width off its margin, so the item would move when
    // hovered. Without an outline at rest, its text stays where it is.
    widgets.inactive.bg_stroke = Stroke::NONE;
    for widget_visuals in [&mut widgets.inactive, &mut widgets.hovered, &mut widgets.active] {
        widget_visuals.corner_radius = CornerRadius::same(8);
    }
}
