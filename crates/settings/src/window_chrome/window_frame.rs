use cyrano_theme::{INK, RAISED};
use eframe::egui::{CornerRadius, Stroke, StrokeKind, Ui};

const WINDOW_RADIUS: u8 = 16;
/// The frame's border, inside the window's edges.
pub(crate) const WINDOW_BORDER_WIDTH: i8 = 1;

/// Paints the rounded frame of a window without a title bar, which clears
/// to transparent: the panels then lie on it without fills of their own.
pub(crate) fn window_frame(ui: &Ui) {
    ui.painter().rect(
        ui.ctx().content_rect(),
        CornerRadius::same(WINDOW_RADIUS),
        INK,
        Stroke::new(f32::from(WINDOW_BORDER_WIDTH), RAISED),
        StrokeKind::Inside,
    );
}
