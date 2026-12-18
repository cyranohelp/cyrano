use cyrano_theme::Typeface;
use eframe::egui::{Align2, Color32, CornerRadius, Painter, Rect, Stroke, StrokeKind, pos2, vec2};

const DESKTOP: Color32 = Color32::from_rgb(0xD5, 0xDA, 0xE1);
const WINDOW: Color32 = Color32::from_rgb(0xFA, 0xFB, 0xFC);
const TITLE_BAR: Color32 = Color32::from_rgb(0xE6, 0xE9, 0xED);
const TEXT_LINE: Color32 = Color32::from_rgb(0xC9, 0xCE, 0xD6);
const TARGET_FILL: Color32 = Color32::from_rgb(0xCF, 0xE3, 0xFF);
const TARGET_OUTLINE: Color32 = Color32::from_rgb(0x2F, 0x6F, 0xDB);
const TITLE_BAR_HEIGHT: f32 = 36.0;
/// Between two lines of the made-up text, and their height.
const LINE_PITCH: f32 = 32.0;
const LINE_HEIGHT: f32 = 12.0;

/// A made-up screen of `screen`'s size, as the user might see it: a window
/// with its title bar and lines of grey text, so that the dimming shows. The
/// target, when there is one, is filled in blue and outlined, so that the ring
/// can be judged against it.
pub(crate) fn paint_made_up_screen(painter: &Painter, screen: Rect, target: Option<Rect>) {
    painter.rect_filled(screen, 0, DESKTOP);
    let window = screen.shrink(8.0);
    painter.rect_filled(window, 8, WINDOW);
    let title_bar = Rect::from_min_size(window.min, vec2(window.width(), TITLE_BAR_HEIGHT));
    painter.rect_filled(title_bar, CornerRadius { nw: 8, ne: 8, sw: 0, se: 0 }, TITLE_BAR);
    let mut top = window.min.y + TITLE_BAR_HEIGHT + LINE_PITCH;
    let mut line_index = 0;
    while top + LINE_HEIGHT < window.max.y {
        // Lines of varied lengths, in two columns, like a page.
        let column_width = window.width() / 2.0 - 64.0;
        for column in 0..2 {
            let share = [0.92, 0.75, 0.86, 0.6, 0.98][(line_index + column * 2) % 5];
            let left = window.min.x + 32.0 + column as f32 * (column_width + 64.0);
            let line = Rect::from_min_size(pos2(left, top), vec2(column_width * share, LINE_HEIGHT));
            painter.rect_filled(line, LINE_HEIGHT / 2.0, TEXT_LINE);
        }
        top += LINE_PITCH;
        line_index += 1;
    }
    if let Some(target) = target {
        painter.rect_filled(target, 4, TARGET_FILL);
        painter.rect_stroke(target, 4, Stroke::new(2.0, TARGET_OUTLINE), StrokeKind::Inside);
        if target.width() >= 80.0 && target.height() >= 24.0 {
            painter.text(target.center(), Align2::CENTER_CENTER, "target", Typeface::regular(16.0), TARGET_OUTLINE);
        }
    }
}
