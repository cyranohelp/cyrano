use cyrano_theme::{INK, OUTLINE, RAISED, TEXT, Typeface};
use eframe::egui::{Align2, CornerRadius, Id, Rect, Stroke, StrokeKind, pos2, vec2};

use crate::panel::icon::Icon;
use crate::panel::panel_painter::PanelPainter;

/// The paging row's height under a long indication's text, with the gap
/// above it, as the canvas spaces it.
pub(crate) const PAGING_ROW_HEIGHT: f32 = PAGING_GAP + PAGING_BUTTON_HEIGHT;
const PAGING_GAP: f32 = 16.0;
const PAGING_BUTTON_HEIGHT: f32 = 52.0;
const PAGING_BUTTON_RADIUS: u8 = 14;
const PAGING_BUTTON_PADDING: f32 = 20.0;
const PAGING_LABEL_SIZE: f32 = 20.0;
const PAGING_ICON_SIZE: f32 = 20.0;
const PAGING_ICON_GAP: f32 = 10.0;
const PAGING_OUTLINE_WIDTH: f32 = 2.0;

/// Under a long indication's text: which page of `page_count` shows, «1 di
/// 2», and the outlined button that turns to the next one, «Continua», or
/// from the last back to the first, «Dall'inizio». Returns whether it was
/// clicked.
pub(crate) fn paint_paging_row(panel_painter: &mut PanelPainter<'_>, page_index: usize, page_count: usize) -> bool {
    panel_painter.gap(PAGING_GAP);
    let user_interface_text = panel_painter.user_interface_text();
    let last_page = page_index + 1 == page_count;
    let (button_label, icon) = if last_page {
        (user_interface_text.first_page, Icon::ChevronLeft)
    } else {
        (user_interface_text.next_page, Icon::ChevronRight)
    };
    let painter = panel_painter.painter().clone();
    let row = Rect::from_min_size(
        pos2(panel_painter.left(), panel_painter.top()),
        vec2(panel_painter.content_width(), PAGING_BUTTON_HEIGHT),
    );
    let page_label = user_interface_text
        .page_of_template
        .replace("{page}", &(page_index + 1).to_string())
        .replace("{page_count}", &page_count.to_string());
    painter.text(row.left_center(), Align2::LEFT_CENTER, page_label, Typeface::regular(PAGING_LABEL_SIZE), OUTLINE);
    let label_galley = painter.layout_no_wrap(button_label.to_string(), Typeface::bold(PAGING_LABEL_SIZE), TEXT);
    let button_width = 2.0 * PAGING_BUTTON_PADDING + label_galley.size().x + PAGING_ICON_GAP + PAGING_ICON_SIZE;
    let button = Rect::from_min_max(pos2(row.max.x - button_width, row.min.y), row.max);
    let response = panel_painter.interact(button, Id::unique("indication-paging-button"));
    let fill = if response.hovered() { RAISED } else { INK };
    let outline = Stroke::new(PAGING_OUTLINE_WIDTH, OUTLINE);
    painter.rect(button, CornerRadius::same(PAGING_BUTTON_RADIUS), fill, outline, StrokeKind::Inside);
    let label_left = button.min.x + PAGING_BUTTON_PADDING;
    painter.galley(pos2(label_left, button.center().y - label_galley.size().y / 2.0), label_galley.clone(), TEXT);
    let icon_x = label_left + label_galley.size().x + PAGING_ICON_GAP + PAGING_ICON_SIZE / 2.0;
    icon.paint(&painter, pos2(icon_x, button.center().y), PAGING_ICON_SIZE, TEXT);
    panel_painter.advance(PAGING_BUTTON_HEIGHT);
    response.clicked()
}
