use cyrano_theme::{RAISED, RED, YELLOW};
use eframe::egui::{CornerRadius, Rect, Sense, Ui, vec2};

const HEIGHT: f32 = 12.0;

/// A bar across the field's width, filled by `used_share`, from 0 to 1: in
/// yellow, and in red once it is full.
pub(crate) fn usage_bar(ui: &mut Ui, used_share: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), HEIGHT), Sense::hover());
    let corner_radius = CornerRadius::same((HEIGHT / 2.0) as u8);
    let painter = ui.painter();
    painter.rect_filled(rect, corner_radius, RAISED);
    let filled_width = rect.width() * used_share.clamp(0.0, 1.0);
    if filled_width > 0.0 {
        let filled_rect = Rect::from_min_size(rect.min, vec2(filled_width.max(HEIGHT), HEIGHT));
        painter.rect_filled(filled_rect, corner_radius, if used_share >= 1.0 { RED } else { YELLOW });
    }
}
