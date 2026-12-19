use cyrano_theme::INK;
#[cfg(not(target_os = "windows"))]
use cyrano_theme::RAISED;
use eframe::egui::Ui;
#[cfg(not(target_os = "windows"))]
use eframe::egui::{CornerRadius, Stroke, StrokeKind};

#[cfg(not(target_os = "windows"))]
const WINDOW_RADIUS: u8 = 16;
/// The frame's border, inside the window's edges.
pub(crate) const WINDOW_BORDER_WIDTH: i8 = 1;

/// Paints the rounded frame of a window without a title bar, which clears
/// to transparent: the panels then lie on it without fills of their own.
#[cfg(not(target_os = "windows"))]
pub(crate) fn window_frame(ui: &Ui) {
    ui.painter().rect(
        ui.ctx().content_rect(),
        CornerRadius::same(WINDOW_RADIUS),
        INK,
        Stroke::new(f32::from(WINDOW_BORDER_WIDTH), RAISED),
        StrokeKind::Inside,
    );
}

/// Paints the frame of a window without a title bar: the panels then lie on
/// it without fills of their own. Windows 11 rounds the window's corners
/// and draws its border itself, as `windows_11_frame` asks, around a window
/// that cannot be transparent: the frame fills it whole.
#[cfg(target_os = "windows")]
pub(crate) fn window_frame(ui: &Ui) {
    ui.painter().rect_filled(ui.ctx().content_rect(), 0, INK);
}
