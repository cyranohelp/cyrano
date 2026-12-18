use cyrano_theme::{INK, YELLOW};
use eframe::egui::{Painter, Pos2, Shape, vec2};

use crate::overlay::blink_cycle::BlinkCycle;

const EYE_RADIUS: f32 = 5.5;
const PUPIL_RADIUS: f32 = 4.5;
/// How much of the pupil shows while the eye is shut.
const SHUT: f32 = 0.1;

/// The mascot's eye at `eye`, blinking once a cycle, in time with the light
/// that spreads from it. `opacity` fades it in and out.
pub(crate) fn paint_blinking_eye(painter: &Painter, eye: Pos2, opacity: f32, time: f64) {
    let openness = BlinkCycle::at(time, 0.0).keyframes(&[(0.0, SHUT), (0.07, 1.0), (0.92, 1.0), (1.0, SHUT)]);
    painter.circle_filled(eye, EYE_RADIUS, YELLOW.gamma_multiply(opacity));
    painter.add(Shape::ellipse_filled(eye, vec2(PUPIL_RADIUS, PUPIL_RADIUS * openness), INK.gamma_multiply(opacity)));
}
