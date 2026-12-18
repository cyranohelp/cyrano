use cyrano_theme::{SURFACE, TEXT, Typeface};
use eframe::egui::{Align, CornerRadius, Label, Layout, Rect, RichText, Sense, Ui, UiBuilder, pos2, vec2};

use crate::settings_theme::{NAME_SIZE, ROW_HEIGHT, ROW_RADIUS};

/// Between the row's edge and its contents, and between one of its contents
/// and the next: the text beside a portrait starts
/// `ROW_PADDING + Portrait::ROW_SIZE + CONTENTS_GAP` in from the row's edge.
pub(crate) const ROW_PADDING: f32 = 12.0;
pub(crate) const CONTENTS_GAP: f32 = 12.0;
/// Between the name and the detail under it.
const NAME_DETAIL_GAP: f32 = 2.0;

/// The design system's row, of a helper, of the user or of a permission:
/// a surface box `ROW_HEIGHT` high across the page, without a border, with
/// its contents from the left, centred down: a portrait or a status disc,
/// then the text, then the actions on the right.
pub(crate) fn row_frame<R>(ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> R {
    tall_row_frame(ui, ROW_HEIGHT, contents).0
}

/// A row `height` tall, which may be taller than `ROW_HEIGHT` while it shows
/// more under its top line: `contents` stay in the top line, `ROW_HEIGHT`
/// tall, as in any row. Returns the row's rectangle too, for what shows
/// under the top line.
pub(crate) fn tall_row_frame<R>(ui: &mut Ui, height: f32, contents: impl FnOnce(&mut Ui) -> R) -> (R, Rect) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(ROW_RADIUS), SURFACE);
    let top_line = Rect::from_min_size(rect.min, vec2(rect.width(), ROW_HEIGHT));
    let contents_rect = top_line.shrink2(vec2(ROW_PADDING, 0.0));
    // A child that leaves `ui`'s cursor where the row's allocation put it:
    // a scope would move it back up to under the top line, and what follows
    // a taller row would be drawn over its lower part.
    let mut contents_ui =
        ui.new_child(UiBuilder::new().max_rect(contents_rect).layout(Layout::left_to_right(Align::Center)));
    contents_ui.spacing_mut().item_spacing.x = CONTENTS_GAP;
    (contents(&mut contents_ui), rect)
}

/// `name`, on one line, and under it what `detail` draws, `detail_height`
/// tall, centred down the row together. The detail's line is as tall as its
/// text, not a control's, as the style has it.
pub(crate) fn name_and_detail(ui: &mut Ui, name: &str, detail_height: f32, detail: impl FnOnce(&mut Ui)) {
    let name_height = ui.fonts_mut(|fonts| fonts.row_height(&Typeface::bold(NAME_SIZE)));
    let block_height = name_height + NAME_DETAIL_GAP + detail_height;
    let available = ui.available_rect_before_wrap();
    let block = Rect::from_min_max(
        pos2(available.left(), available.center().y - block_height / 2.0),
        pos2(available.right(), available.center().y + block_height / 2.0),
    );
    ui.scope_builder(UiBuilder::new().max_rect(block).layout(Layout::top_down(Align::Min)), |ui| {
        ui.spacing_mut().item_spacing.y = NAME_DETAIL_GAP;
        ui.spacing_mut().interact_size.y = detail_height;
        ui.add(Label::new(RichText::new(name).font(Typeface::bold(NAME_SIZE)).color(TEXT)).truncate());
        detail(ui);
    });
}
