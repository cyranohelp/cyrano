use cyrano_theme::YELLOW;
use eframe::egui::{CornerRadius, Painter, Rect, Stroke, StrokeKind};

use crate::settings_theme::{FOCUS_RING_GAP, FOCUS_RING_WIDTH};

/// The keyboard focus of a control in `rect` with corners of `radius`: the
/// design system's yellow ring outside it, following its corners, so that
/// it never looks like what is chosen, whose border is inside.
pub(crate) fn focus_ring(painter: &Painter, rect: Rect, radius: u8) {
    let ring_rect = rect.expand(FOCUS_RING_GAP);
    let ring_radius = radius.saturating_add(FOCUS_RING_GAP as u8);
    painter.rect_stroke(
        ring_rect,
        CornerRadius::same(ring_radius),
        Stroke::new(FOCUS_RING_WIDTH, YELLOW),
        StrokeKind::Outside,
    );
}
