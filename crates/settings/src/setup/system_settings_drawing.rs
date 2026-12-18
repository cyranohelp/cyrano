use cyrano_theme::{INK, OUTLINE, RAISED, TEXT, Typeface, YELLOW};
use eframe::egui::{
    Align2, Color32, CornerRadius, Rect, Sense, Stroke, StrokeKind, TextureHandle, Ui, Vec2, pos2, vec2,
};

/// macOS's own colours for its settings, so that the drawing looks like the
/// pane the user is about to see.
const PANE_FILL: Color32 = Color32::from_rgb(0x1E, 0x1E, 0x1E);
const ROW_FILL: Color32 = Color32::from_rgb(0x2A, 0x2A, 0x2A);
const SWITCH_ON: Color32 = Color32::from_rgb(0x0A, 0x84, 0xFF);

const PADDING: f32 = 12.0;
const BORDER: f32 = 1.0;
const CAPTION_SIZE: f32 = 13.0;
const ROW_HEIGHT: f32 = 44.0;
const APP_ICON_SIZE: f32 = 26.0;
/// The corners of macOS's application icons, at the drawing's size.
const APP_ICON_RADIUS: u8 = 6;
/// Between the caption and the row.
const CAPTION_GAP: f32 = 10.0;
const SWITCH_SIZE: Vec2 = vec2(38.0, 22.0);

/// A drawing of the row that grants screen recording in the system's
/// settings: `place`, then Cyrano with its switch on, ringed in yellow.
pub(crate) fn system_settings_drawing(ui: &mut Ui, place: &str, logo: &TextureHandle) {
    let caption = ui.painter().layout(
        place.to_string(),
        Typeface::regular(CAPTION_SIZE),
        OUTLINE,
        ui.available_width() - 2.0 * PADDING,
    );
    // The pane's outline lies outside its padding, as the canvas draws it.
    let height = 2.0 * (PADDING + BORDER) + caption.size().y + CAPTION_GAP + ROW_HEIGHT;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let painter = ui.painter();
    painter.rect(rect, CornerRadius::same(12), PANE_FILL, Stroke::new(1.0, RAISED), StrokeKind::Inside);
    let inner = rect.shrink(PADDING + BORDER);
    painter.galley(inner.left_top(), caption, OUTLINE);
    let row = Rect::from_min_max(pos2(inner.left(), inner.bottom() - ROW_HEIGHT), inner.right_bottom());
    painter.rect_filled(row, CornerRadius::same(8), ROW_FILL);
    let icon =
        Rect::from_min_size(pos2(row.left() + 12.0, row.center().y - APP_ICON_SIZE / 2.0), Vec2::splat(APP_ICON_SIZE));
    let whole_texture = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    // The application's icon: the logo on its dark rounded square.
    painter.rect_filled(icon, CornerRadius::same(APP_ICON_RADIUS), INK);
    painter.image(logo.id(), icon, whole_texture, Color32::WHITE);
    painter.text(
        pos2(icon.right() + 10.0, row.center().y),
        Align2::LEFT_CENTER,
        "Cyrano",
        Typeface::regular(15.0),
        TEXT,
    );
    let switch = Rect::from_min_size(
        pos2(row.right() - 12.0 - SWITCH_SIZE.x, row.center().y - SWITCH_SIZE.y / 2.0),
        SWITCH_SIZE,
    );
    let switch_radius = CornerRadius::same(11);
    painter.rect_stroke(switch.expand(4.5), CornerRadius::same(15), Stroke::new(3.0, YELLOW), StrokeKind::Middle);
    painter.rect_filled(switch, switch_radius, SWITCH_ON);
    painter.circle_filled(pos2(switch.right() - 11.0, switch.center().y), 9.0, Color32::WHITE);
}
