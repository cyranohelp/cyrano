use eframe::egui::{Painter, Rect, Stroke, StrokeKind};

use crate::caution_look::CautionLook;
use crate::overlay::paint_dimming_around::paint_dimming_around;
use crate::overlay::ring_around::ring_around;

/// How far the ring stands outside the target, in points: the user takes
/// the ring for the target. The AI support session counts a click on the
/// target farther out still.
pub(crate) const RING_OUTSET: f32 = 12.0;
pub(crate) const RING_RADIUS: f32 = 14.0;
const RING_WIDTH: f32 = 5.0;

/// Dims everything but the target, and rings it, within `screen`, as `caution_look` says. The
/// dimming's edge, which is not smoothed, runs along the middle of the ring,
/// which covers it.
pub(crate) fn paint_target_marks(painter: &Painter, screen: Rect, target: Rect, caution_look: CautionLook) {
    let ring = ring_around(target, screen);
    let half_ring_width = RING_WIDTH / 2.0;
    paint_dimming_around(
        painter,
        screen,
        ring.shrink(half_ring_width),
        RING_RADIUS - half_ring_width,
        caution_look.dimming,
    );
    painter.rect_stroke(ring, RING_RADIUS, Stroke::new(RING_WIDTH, caution_look.accent), StrokeKind::Inside);
}
