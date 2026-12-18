use std::f32::consts::FRAC_PI_2;

use eframe::egui::{Color32, Mesh, Painter, Pos2, Rect, Shape, pos2, vec2};

/// How many segments draw each rounded corner of the hole.
const CORNER_SEGMENTS: usize = 16;

/// Dims all of `screen` except `hole`, whose corners are rounded by `radius`.
///
/// It paints one mesh, which egui does not feather: the edges of separate
/// shapes, each feathered, let the screen show through in thin lines where
/// they meet. The hole's own edge is therefore not smoothed either: whoever
/// calls it covers that edge.
pub(crate) fn paint_dimming_around(painter: &Painter, screen: Rect, hole: Rect, radius: f32, colour: Color32) {
    // A hole narrower than its two corners, around a tiny target, would
    // otherwise cross its bands over each other; egui rounds the ring's
    // corners within the same bound.
    let radius = radius.min(hole.width() / 2.0).min(hole.height() / 2.0);
    let mut mesh = Mesh::default();
    // Between the corners, a band from each side of the hole to the screen's
    // edge, as wide as the hole's straight side.
    let (inner_left, inner_right) = (hole.min.x + radius, hole.max.x - radius);
    let (inner_top, inner_bottom) = (hole.min.y + radius, hole.max.y - radius);
    add_quad(
        &mut mesh,
        colour,
        [
            pos2(inner_left, screen.min.y),
            pos2(inner_right, screen.min.y),
            pos2(inner_right, hole.min.y),
            pos2(inner_left, hole.min.y),
        ],
    );
    add_quad(
        &mut mesh,
        colour,
        [
            pos2(inner_left, hole.max.y),
            pos2(inner_right, hole.max.y),
            pos2(inner_right, screen.max.y),
            pos2(inner_left, screen.max.y),
        ],
    );
    add_quad(
        &mut mesh,
        colour,
        [
            pos2(screen.min.x, inner_top),
            pos2(hole.min.x, inner_top),
            pos2(hole.min.x, inner_bottom),
            pos2(screen.min.x, inner_bottom),
        ],
    );
    add_quad(
        &mut mesh,
        colour,
        [
            pos2(hole.max.x, inner_top),
            pos2(screen.max.x, inner_top),
            pos2(screen.max.x, inner_bottom),
            pos2(hole.max.x, inner_bottom),
        ],
    );
    let corners = [
        (screen.left_top(), pos2(inner_left, inner_top), 2.0 * FRAC_PI_2),
        (screen.right_top(), pos2(inner_right, inner_top), 3.0 * FRAC_PI_2),
        (screen.right_bottom(), pos2(inner_right, inner_bottom), 0.0),
        (screen.left_bottom(), pos2(inner_left, inner_bottom), FRAC_PI_2),
    ];
    for (screen_corner, arc_centre, start_angle) in corners {
        add_corner(&mut mesh, colour, screen_corner, arc_centre, radius, start_angle);
    }
    painter.add(Shape::mesh(mesh));
}

fn add_quad(mesh: &mut Mesh, colour: Color32, corners: [Pos2; 4]) {
    let first = mesh.vertices.len() as u32;
    for corner in corners {
        mesh.colored_vertex(corner, colour);
    }
    mesh.add_triangle(first, first + 1, first + 2);
    mesh.add_triangle(first, first + 2, first + 3);
}

/// The area between a corner of the screen and the hole's rounded corner
/// whose arc is centred on `arc_centre`: a fan from the screen's corner over
/// the arc, and over the edges that lead from the arc's ends to the bands
/// beside it.
fn add_corner(mesh: &mut Mesh, colour: Color32, screen_corner: Pos2, arc_centre: Pos2, radius: f32, start_angle: f32) {
    let arc_point = |index: usize| {
        let angle = start_angle + FRAC_PI_2 * index as f32 / CORNER_SEGMENTS as f32;
        let direction = vec2(angle.cos(), angle.sin());
        // The ends point along an axis, exactly, so that they meet the bands'
        // vertices with no crack between them.
        let exact_direction = if index == 0 || index == CORNER_SEGMENTS { direction.round() } else { direction };
        arc_centre + radius * exact_direction
    };
    let (arc_start, arc_end) = (arc_point(0), arc_point(CORNER_SEGMENTS));
    // The arc's ends sit on the bands' inner edges; the band beside each end
    // reaches the screen's edge straight across from it.
    let band_edge = |arc_end_point: Pos2| {
        if (arc_end_point.x - arc_centre.x).abs() > (arc_end_point.y - arc_centre.y).abs() {
            pos2(screen_corner.x, arc_end_point.y)
        } else {
            pos2(arc_end_point.x, screen_corner.y)
        }
    };
    let first = mesh.vertices.len() as u32;
    mesh.colored_vertex(screen_corner, colour);
    mesh.colored_vertex(band_edge(arc_start), colour);
    for index in 0..=CORNER_SEGMENTS {
        mesh.colored_vertex(arc_point(index), colour);
    }
    mesh.colored_vertex(band_edge(arc_end), colour);
    let last = mesh.vertices.len() as u32 - 1;
    for vertex in first + 1..last {
        mesh.add_triangle(first, vertex, vertex + 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_corner_meets_the_bands_beside_it_at_their_edges() {
        // Setup SUT
        let screen = Rect::from_min_max(pos2(0.0, 0.0), pos2(100.0, 100.0));
        let arc_centre = pos2(70.0, 30.0);
        let mut mesh = Mesh::default();

        // Exercise
        add_corner(&mut mesh, Color32::BLACK, screen.right_top(), arc_centre, 10.0, 3.0 * FRAC_PI_2);

        // Verify
        let first_vertex = mesh.vertices[1].pos;
        let last_vertex = mesh.vertices.last().unwrap().pos;
        assert_eq!((first_vertex, last_vertex), (pos2(70.0, 0.0), pos2(100.0, 30.0)));
    }
}
