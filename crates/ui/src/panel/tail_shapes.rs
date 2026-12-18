use std::f32::consts::{PI, TAU};

use eframe::egui::{Color32, Mesh, Pos2, Rect, Shape, Stroke, Vec2, pos2, vec2};

use crate::placement::{TAIL_APEX, TailSide};
use crate::theme::{BORDER_WIDTH, TAIL_HEIGHT, TAIL_WIDTH};

/// The curves where the tail's sides flow into the box's border.
const JOIN_RADIUS: f32 = 12.0;
const APEX_RADIUS: f32 = 3.0;
const ARC_STEPS: usize = 10;

/// The tail in `tail_rect`, on `tail_side` of the box: `fill` with an
/// `outline` like the box's border, along `tail_outline`. Its fill covers the
/// border between the two curves where the outline leaves the box's border.
pub(crate) fn tail_shapes(tail_rect: Rect, tail_side: TailSide, fill: Color32, outline: Color32) -> (Shape, Shape) {
    let to_window = |point: Vec2| tail_frame_to_window(tail_rect, tail_side, point);
    let outline_points = outline_in_tail_frame();
    // The ink also covers the border's inner half, and a little more, between
    // the joins.
    let inner_depth = -BORDER_WIDTH - 1.0;
    let ink_outline: Vec<Vec2> = outline_points
        .iter()
        .copied()
        .chain([vec2(outline_points[outline_points.len() - 1].x, inner_depth), vec2(outline_points[0].x, inner_depth)])
        .collect();
    // Every point of the outline is in sight of this one, so a fan from it
    // fills the shape.
    let fan_centre = to_window(vec2(TAIL_APEX, inner_depth / 2.0));
    let mut ink = Mesh::default();
    ink.colored_vertex(fan_centre, fill);
    for &point in &ink_outline {
        ink.colored_vertex(to_window(point), fill);
    }
    let count = ink_outline.len() as u32;
    for index in 0..count {
        ink.add_triangle(0, 1 + index, 1 + (index + 1) % count);
    }
    let outline_shape = Shape::line(
        outline_points.into_iter().map(to_window).collect::<Vec<Pos2>>(),
        Stroke::new(BORDER_WIDTH, outline),
    );
    (Shape::mesh(ink), outline_shape)
}

/// The triangle that the tail's outline rounds, in `tail_rect`, on
/// `tail_side` of the box, along the middle of its border: its corners on
/// the box's border and its apex. Three edges are far cheaper to measure the
/// distance to than the outline's curves, which the backdrop's smooth union
/// with the box rounds alike.
pub(crate) fn tail_triangle(tail_rect: Rect, tail_side: TailSide) -> [Pos2; 3] {
    let (left_corner, apex, right_corner) = triangle_in_tail_frame();
    [left_corner, apex, right_corner].map(|point| tail_frame_to_window(tail_rect, tail_side, point))
}

/// The corners and the apex of the tail's triangle in its own frame: x along
/// the box's edge from the tail's start, its left or top end, y outwards
/// from the edge.
fn triangle_in_tail_frame() -> (Vec2, Vec2, Vec2) {
    let border_middle = -BORDER_WIDTH / 2.0;
    (vec2(0.0, border_middle), vec2(TAIL_APEX, TAIL_HEIGHT - BORDER_WIDTH / 2.0), vec2(TAIL_WIDTH, border_middle))
}

/// The outline in the tail's own frame: it flows out of the box's border in
/// a curve on each side, and is rounded at its apex, with no sharp angle. It
/// runs along the middle of the border, so that its stroke continues the
/// border's, and starts and ends on it.
fn outline_in_tail_frame() -> Vec<Vec2> {
    let (left_corner, apex, right_corner) = triangle_in_tail_frame();
    let left_join = fillet(left_corner, vec2(-1.0, 0.0), (apex - left_corner).normalized(), JOIN_RADIUS);
    let rounded_apex = fillet(apex, (left_corner - apex).normalized(), (right_corner - apex).normalized(), APEX_RADIUS);
    let mut right_join = fillet(right_corner, vec2(1.0, 0.0), (apex - right_corner).normalized(), JOIN_RADIUS);
    right_join.reverse();
    left_join.into_iter().chain(rounded_apex).chain(right_join).collect()
}

fn tail_frame_to_window(tail_rect: Rect, tail_side: TailSide, point: Vec2) -> Pos2 {
    match tail_side {
        TailSide::Top => pos2(tail_rect.min.x + point.x, tail_rect.max.y - point.y),
        TailSide::Bottom => pos2(tail_rect.min.x + point.x, tail_rect.min.y + point.y),
        TailSide::Left => pos2(tail_rect.max.x - point.y, tail_rect.min.y + point.x),
        TailSide::Right => pos2(tail_rect.min.x + point.y, tail_rect.min.y + point.x),
    }
}

/// The arc of radius `radius` that rounds the corner at `corner` between the
/// rays along `from` and `to`, from the point where it leaves the first ray
/// to where it meets the second.
fn fillet(corner: Vec2, from: Vec2, to: Vec2, radius: f32) -> Vec<Vec2> {
    let half_angle = from.dot(to).clamp(-1.0, 1.0).acos() / 2.0;
    let tangent_distance = radius / half_angle.tan();
    let centre = corner + (from + to).normalized() * (radius / half_angle.sin());
    let start_angle = (corner + from * tangent_distance - centre).angle();
    let end_angle = (corner + to * tangent_distance - centre).angle();
    let mut turn = end_angle - start_angle;
    if turn > PI {
        turn -= TAU;
    } else if turn < -PI {
        turn += TAU;
    }
    (0..=ARC_STEPS)
        .map(|step| centre + Vec2::angled(start_angle + turn * step as f32 / ARC_STEPS as f32) * radius)
        .collect()
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Shape, pos2};

    use super::*;

    #[test]
    fn the_tail_outline_leaves_the_box_border_along_it_with_no_angle() {
        // Setup SUT
        let tail_rect = Rect::from_min_size(pos2(100.0, 72.0), vec2(TAIL_WIDTH, TAIL_HEIGHT));

        // Exercise
        let (_, outline_shape) = tail_shapes(tail_rect, TailSide::Top, Color32::BLACK, Color32::YELLOW);

        // Verify
        let Shape::Path(outline_path) = outline_shape else { panic!("the outline is a path") };
        let points = &outline_path.points;
        let border_middle_y = tail_rect.max.y + BORDER_WIDTH / 2.0;
        let first_direction = (points[1] - points[0]).normalized();
        assert!((points[0].y - border_middle_y).abs() < 0.01 && first_direction.y.abs() < 0.2);
    }
}
