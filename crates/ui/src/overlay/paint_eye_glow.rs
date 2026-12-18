use std::f32::consts::TAU;

use cyrano_theme::YELLOW;
use eframe::egui::{Color32, Mesh, Painter, Pos2, Rect, Shape, pos2, vec2};

use crate::overlay::blink_cycle::BlinkCycle;

/// The light starts as the eye has reopened.
const LIGHT_DELAY: f64 = 0.1;
/// The wave's brightest ring, as a share of its radius.
const WAVE_CREST: f32 = 0.68;
/// How far the crest gets past the screen's farthest corner.
const WAVE_OVERSHOOT: f32 = 1.05;
const HALO_RADIUS: f32 = 90.0;
const SEGMENTS: usize = 128;

/// The light the mascot casts while he looks at the screen: a halo that
/// flares around his eye as it reopens, and a broad wave of light that
/// spreads from it at a constant speed and reaches the screen's farthest
/// corner as he next blinks. `opacity` fades it in and out.
pub(crate) fn paint_eye_glow(painter: &Painter, screen: Rect, eye: Pos2, opacity: f32, time: f64) {
    let blink_cycle = BlinkCycle::at(time, LIGHT_DELAY);
    let farthest_corner = [screen.left_top(), screen.right_top(), screen.right_bottom(), screen.left_bottom()]
        .into_iter()
        .map(|corner| corner.distance(eye))
        .fold(0.0, f32::max);
    let wave_radius = farthest_corner * WAVE_OVERSHOOT / WAVE_CREST * (0.03 + 0.97 * blink_cycle.progress());
    let wave_opacity = opacity * blink_cycle.keyframes(&[(0.0, 0.0), (0.08, 1.0), (0.75, 0.85), (1.0, 0.0)]);
    let wave_colour = YELLOW.gamma_multiply(0.26 * wave_opacity);
    paint_radial_gradient(
        painter,
        eye,
        wave_radius,
        &[(0.08, Color32::TRANSPARENT), (WAVE_CREST, wave_colour), (1.0, Color32::TRANSPARENT)],
    );
    let flare = ease_out(blink_cycle.keyframes(&[(0.0, 0.0), (0.12, 1.0), (1.0, 0.0)]));
    let halo_radius = HALO_RADIUS * (0.85 + 0.3 * flare);
    let halo_opacity = opacity * (0.6 + 0.4 * flare);
    paint_radial_gradient(
        painter,
        eye,
        halo_radius,
        &[
            (0.0, Color32::from_rgba_unmultiplied(255, 236, 150, 115).gamma_multiply(halo_opacity)),
            (0.45, YELLOW.gamma_multiply(0.12 * halo_opacity)),
            (1.0, Color32::TRANSPARENT),
        ],
    );
}

fn ease_out(value: f32) -> f32 {
    1.0 - (1.0 - value).powi(2)
}

/// A disc around `centre` whose colour goes through `stops`, given as (share
/// of `radius`, colour) from the inside out.
fn paint_radial_gradient(painter: &Painter, centre: Pos2, radius: f32, stops: &[(f32, Color32)]) {
    let mut mesh = Mesh::default();
    for &(share, colour) in stops {
        for segment in 0..SEGMENTS {
            let angle = TAU * segment as f32 / SEGMENTS as f32;
            let point = centre + share * radius * vec2(angle.cos(), angle.sin());
            mesh.colored_vertex(pos2(point.x, point.y), colour);
        }
    }
    let segments = SEGMENTS as u32;
    for ring in 0..stops.len() as u32 - 1 {
        for segment in 0..segments {
            let next_segment = (segment + 1) % segments;
            let inner = ring * segments;
            let outer = inner + segments;
            mesh.add_triangle(inner + segment, outer + segment, outer + next_segment);
            mesh.add_triangle(inner + segment, outer + next_segment, inner + next_segment);
        }
    }
    painter.add(Shape::mesh(mesh));
}
