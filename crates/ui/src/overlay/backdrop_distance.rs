use eframe::egui::{Pos2, Rect, Vec2, pos2, vec2};

use crate::overlay::backdrop::FADE_WIDTH;
use crate::overlay::backdrop_shape::BackdropShape;
use crate::overlay::mascot_distance_field::{EXACT_REACH, MascotDistanceField, OVAL_OUTSET};
use crate::overlay::triangle::Triangle;
use crate::panel::tail_triangle;
use crate::placement::MascotPose;
use crate::theme::{BORDER_WIDTH, PANEL_RADIUS};

/// The narrowest a turning mascot is taken to be, as a share of his width:
/// halfway through a turn he has no width, and no point of the overlay maps
/// back into his own frame.
const NARROWEST_FACING: f32 = 0.02;
/// How far the smooth union of the panel's parts rounds the corners where
/// they meet, in points. With their plain union, the fade shows a lighter
/// crease along the points equally far from two parts, such as the box and
/// its pills. The union reaches at most a quarter of it beyond the parts, in
/// the gaps between them that the fade darkens anyway.
const BLEND: f32 = 12.0;
/// The same where the nose leaves the mascot's body, wider, so that the
/// nose's backdrop flows out of the body's instead of reading as a stub.
const NOSE_BLEND: f32 = 24.0;
/// The same between the mascot and the panel, wider still, so that the oval
/// around him flows into the panel's backdrop through a broad neck, around
/// the tail he perches on or stands by.
const MASCOT_BLEND: f32 = 72.0;
// Where the mascot's distance can still change the darkness, through the
// blend with the panel, the field gives it exactly.
const _: () = assert!(EXACT_REACH >= FADE_WIDTH + MASCOT_BLEND);

/// How far the smooth union pulls the distance below the nearest part's, at
/// most: by a quarter of each blend along the way from the nose to the body,
/// to the panel, and to one of the panel's parts. The backdrop's darkness
/// reaches this much farther than the fade.
pub(crate) const SMOOTH_UNION_OUTSET: f32 = (NOSE_BLEND + MASCOT_BLEND + BLEND) / 4.0;
/// Farther than this from every part, a point has no darkness.
const REACH: f32 = FADE_WIDTH + SMOOTH_UNION_OUTSET;

/// How far each point of the overlay is from the backdrop's shape: the
/// panel's rounded box, each of its pills, its tail and the mascot, his body
/// and his nose, as one shape, their smooth union.
pub(crate) struct BackdropDistance<'a> {
    panel_box: Rect,
    /// Each rounded by half its height.
    pill_rects: Vec<Rect>,
    /// The rectangle around the tail's triangle and its stroke.
    tail_bounds: Rect,
    /// The triangle along the middle of the tail's border.
    tail_triangle: Triangle,
    /// The nose's shaft, a rectangle however the mascot stands: its middle,
    /// the directions along and across it, and its half sizes along them.
    shaft_centre: Pos2,
    shaft_along: Vec2,
    shaft_across: Vec2,
    shaft_half_size: Vec2,
    /// The nose's arrowhead.
    head: Triangle,
    mascot_pose: MascotPose,
    body_top_left: Vec2,
    mascot_distance_field: &'a MascotDistanceField,
    /// The rectangles around the nose, the oval around the body, and both:
    /// no point is nearer each than its rectangle, a cheap bound before its
    /// distance.
    nose_bounds: Rect,
    mascot_bounds: Rect,
}

impl<'a> BackdropDistance<'a> {
    pub(crate) fn new(
        backdrop_shape: &BackdropShape,
        mascot_distance_field: &'a MascotDistanceField,
    ) -> BackdropDistance<'a> {
        let mascot_pose = backdrop_shape.mascot_pose;
        let shaft_rect = mascot_pose.shaft_rect();
        let shaft_corners =
            [shaft_rect.left_top(), shaft_rect.right_top(), shaft_rect.right_bottom(), shaft_rect.left_bottom()]
                .map(|corner| mascot_pose.overlay_point(corner.to_vec2()));
        let head_corners = mascot_pose.head_points().map(|head_point| mascot_pose.overlay_point(head_point));
        let (tilt_sin, tilt_cos) = mascot_pose.tilt.sin_cos();
        let tail_corners = tail_triangle(backdrop_shape.tail_rect, backdrop_shape.tail_side);
        // The tail's stroke reaches half the border beyond its triangle.
        let tail_bounds = Rect::from_points(&tail_corners).expand(BORDER_WIDTH / 2.0);
        let nose_bounds = Rect::from_points(&shaft_corners).union(Rect::from_points(&head_corners));
        BackdropDistance {
            panel_box: backdrop_shape.panel_box,
            pill_rects: backdrop_shape.pill_rects.clone(),
            tail_bounds,
            tail_triangle: Triangle::new(tail_corners),
            shaft_centre: mascot_pose.overlay_point(shaft_rect.center().to_vec2()),
            // The mascot's own x, mirrored and narrowed as he faces, then
            // tilted, and his own y, tilted.
            shaft_along: vec2(tilt_cos, tilt_sin),
            shaft_across: vec2(-tilt_sin, tilt_cos),
            shaft_half_size: vec2(shaft_rect.width() * mascot_pose.facing.abs(), shaft_rect.height()) / 2.0,
            head: Triangle::new(head_corners),
            mascot_pose,
            body_top_left: mascot_pose.body_rect().min.to_vec2(),
            mascot_distance_field,
            nose_bounds,
            mascot_bounds: nose_bounds.union(mascot_pose.body_bounds().expand(OVAL_OUTSET)),
        }
    }

    /// The rectangles beyond which each part is too far for the backdrop to
    /// show: a point outside all of them has no darkness.
    pub(crate) fn reaches(&self) -> Vec<Rect> {
        let panel_reaches =
            std::iter::once(self.panel_box).chain(self.pill_rects.iter().copied()).map(|rect| rect.expand(REACH));
        panel_reaches.chain([self.tail_bounds.expand(REACH), self.mascot_bounds.expand(REACH)]).collect()
    }

    /// How far `point` is beyond the shape, in points: 0 within it. Exact up
    /// to `FADE_WIDTH`, where the backdrop has faded away, and never less
    /// beyond. Each part's distance is computed only while no cheaper one has
    /// found the point within the shape, which the smooth union only widens:
    /// the panel's box covers most of it.
    pub(crate) fn distance(&self, point: Pos2) -> f32 {
        let mut distance = rounded_rect_distance(point, self.panel_box, f32::from(PANEL_RADIUS));
        for pill_rect in &self.pill_rects {
            let pill_distance = rounded_rect_distance(point, *pill_rect, pill_rect.height() / 2.0);
            distance = smooth_min(distance, pill_distance, BLEND);
        }
        // No point is nearer the tail than the rectangle around it: a cheap
        // bound, which changes nothing from a blend's width farther.
        if distance > 0.0 && rounded_rect_distance(point, self.tail_bounds, 0.0) < distance + BLEND {
            let tail_distance = self.tail_triangle.distance(point) - BORDER_WIDTH / 2.0;
            distance = smooth_min(distance, tail_distance, BLEND);
        }
        // Likewise for the mascot, whose smooth union of the nose and the body
        // can come nearer than their rectangle by a quarter of their blends.
        let mascot_bound = rounded_rect_distance(point, self.mascot_bounds, 0.0) - (BLEND + NOSE_BLEND) / 4.0;
        if distance > 0.0 && mascot_bound < distance + MASCOT_BLEND {
            distance = smooth_min(distance, self.mascot_distance(point), MASCOT_BLEND);
        }
        distance.max(0.0)
    }

    /// The distance from `point` to the mascot, his body and his nose.
    fn mascot_distance(&self, point: Pos2) -> f32 {
        let body_distance = self.body_distance(point);
        let nose_bound = rounded_rect_distance(point, self.nose_bounds, 0.0) - BLEND / 4.0;
        if nose_bound >= body_distance + NOSE_BLEND {
            return body_distance;
        }
        let nose_distance = smooth_min(self.shaft_distance(point), self.head.distance(point), BLEND);
        smooth_min(body_distance, nose_distance, NOSE_BLEND)
    }

    /// The distance from `point` to the nose's shaft, measured along and
    /// across it.
    fn shaft_distance(&self, point: Pos2) -> f32 {
        let offset = point - self.shaft_centre;
        let shaft_point = pos2(offset.dot(self.shaft_along), offset.dot(self.shaft_across));
        rounded_rect_distance(shaft_point, Rect::from_center_size(Pos2::ZERO, self.shaft_half_size * 2.0), 0.0)
    }

    /// The distance from `point` to the mascot's body. A turning mascot is
    /// narrower than his distance field, so the distance across him shrinks
    /// with his width, as the distance field's direction says.
    fn body_distance(&self, point: Pos2) -> f32 {
        let facing = self.mascot_pose.facing.abs().max(NARROWEST_FACING);
        let mirrored_point = self.mascot_pose.untilted_point(point);
        let local_point = vec2(mirrored_point.x / self.mascot_pose.facing.signum() / facing, mirrored_point.y);
        let body_point = local_point - self.body_top_left;
        let distance = self.mascot_distance_field.distance(body_point);
        if facing >= 1.0 {
            return distance;
        }
        let outward = self.mascot_distance_field.outward_direction(body_point);
        distance * facing / (outward.x * outward.x + facing * facing * outward.y * outward.y).sqrt()
    }
}

/// The smooth minimum of the distances `a` and `b`: their minimum, but where
/// they are within `blend` of each other, less, by up to a quarter of `blend`
/// where they are equal, so that the union of two shapes has no crease where
/// they meet. The polynomial smooth minimum, whose slope stays within that of
/// `a` and `b`.
fn smooth_min(a: f32, b: f32, blend: f32) -> f32 {
    let closeness = (blend - (a - b).abs()).max(0.0) / blend;
    a.min(b) - closeness * closeness * blend / 4.0
}

/// The signed distance from `point` to `rect` with corners of `radius`:
/// negative inside it.
fn rounded_rect_distance(point: Pos2, rect: Rect, radius: f32) -> f32 {
    let radius = radius.min(rect.width() / 2.0).min(rect.height() / 2.0);
    let offset = (point - rect.center()).abs() - (rect.size() / 2.0 - Vec2::splat(radius));
    let outside = vec2(offset.x.max(0.0), offset.y.max(0.0)).length();
    outside + offset.x.max(offset.y).min(0.0) - radius
}

#[cfg(test)]
mod tests {
    use eframe::egui::pos2;

    use super::*;
    use crate::placement::{PanelPlacement, Staging};

    #[test]
    fn a_point_inside_a_rectangle_is_at_a_negative_distance() {
        // Exercise
        let distance =
            rounded_rect_distance(pos2(50.0, 50.0), Rect::from_min_size(Pos2::ZERO, vec2(100.0, 100.0)), 0.0);

        // Verify
        assert_eq!(distance, -50.0);
    }

    #[test]
    fn a_point_beside_a_rectangle_is_as_far_as_its_edge() {
        // Exercise
        let distance =
            rounded_rect_distance(pos2(130.0, 50.0), Rect::from_min_size(Pos2::ZERO, vec2(100.0, 100.0)), 10.0);

        // Verify
        assert_eq!(distance, 30.0);
    }

    #[test]
    fn a_point_off_a_rounded_corner_is_as_far_as_the_rounding() {
        // Exercise
        let distance =
            rounded_rect_distance(pos2(110.0, 110.0), Rect::from_min_size(Pos2::ZERO, vec2(100.0, 100.0)), 10.0);

        // Verify: from the corner's centre at (90, 90), less its radius.
        assert!((distance - (20.0 * 2.0_f32.sqrt() - 10.0)).abs() < 0.001, "{distance}");
    }

    #[test]
    fn the_distance_changes_no_faster_than_a_walk_between_the_panel_and_the_perched_mascot() {
        // Setup SUT
        let staging = Staging::at_rest(
            vec2(500.0, 340.0),
            0,
            Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 800.0)),
            &PanelPlacement { side_margin: 24.0, top_margin: 24.0, bottom_margin: 64.0 },
        );
        let mascot_distance_field = MascotDistanceField::load();
        let backdrop_distance = BackdropDistance::new(&BackdropShape::of(&staging, Vec::new()), &mascot_distance_field);

        // Exercise: down through the mascot, where their fades meet, into the
        // panel, then across, between the mascot's feet and the panel, through
        // the tail.
        let step = 0.25;
        let body_centre = staging.mascot_pose.body_centre();
        let down = (0..800).map(|index| pos2(body_centre.x, body_centre.y - 80.0 + index as f32 * step));
        let across =
            (0..1600).map(|index| pos2(body_centre.x - 200.0 + index as f32 * step, staging.panel_box.min.y - 15.0));
        // Only the distances within the fade show, and only they are exact.
        let largest_change = |points: Vec<Pos2>| {
            points
                .windows(2)
                .map(|pair| (backdrop_distance.distance(pair[0]), backdrop_distance.distance(pair[1])))
                .filter(|(from, to)| from.min(*to) < FADE_WIDTH)
                .map(|(from, to)| (to - from).abs())
                .fold(0.0_f32, f32::max)
        };
        let largest_changes = [largest_change(down.collect()), largest_change(across.collect())];

        // Verify: a step changes the distance by no more than its length,
        // and the field's rounding of a quarter of a point.
        assert!(largest_changes.iter().all(|&largest| largest <= step + 0.26), "{largest_changes:?}");
    }

    #[test]
    fn a_point_under_the_box_beside_a_pill_is_outside_the_shape_and_farther_than_one_under_the_pill() {
        // Setup SUT
        let staging = Staging::at_rest(
            vec2(500.0, 340.0),
            1,
            Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 800.0)),
            &PanelPlacement { side_margin: 24.0, top_margin: 24.0, bottom_margin: 64.0 },
        );
        let pills_band = staging.pills_band().expect("the staging has pills");
        let pill_rect = Rect::from_min_max(pos2(pills_band.max.x - 130.0, pills_band.min.y), pills_band.max);
        let mascot_distance_field = MascotDistanceField::load();
        let backdrop_distance =
            BackdropDistance::new(&BackdropShape::of(&staging, vec![pill_rect]), &mascot_distance_field);

        // Exercise: in the pills' band, 100 points left of the pill, and in
        // the pill's middle.
        let beside_pill = backdrop_distance.distance(pos2(pill_rect.min.x - 100.0, pill_rect.center().y));
        let under_pill = backdrop_distance.distance(pill_rect.center());

        // Verify
        assert!(beside_pill > 0.0 && beside_pill > under_pill, "{beside_pill} beside, {under_pill} under");
    }

    #[test]
    fn a_point_between_the_perched_mascot_and_the_box_is_well_within_their_neck() {
        // Setup SUT
        let staging = Staging::at_rest(
            vec2(500.0, 340.0),
            0,
            Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 800.0)),
            &PanelPlacement { side_margin: 24.0, top_margin: 24.0, bottom_margin: 64.0 },
        );
        let mascot_distance_field = MascotDistanceField::load();
        let backdrop_distance = BackdropDistance::new(&BackdropShape::of(&staging, Vec::new()), &mascot_distance_field);

        // Exercise: 14 points above the box, under the mascot, 80 points from
        // the box's right edge, away from the tail.
        let distance = backdrop_distance.distance(pos2(staging.panel_box.max.x - 80.0, staging.panel_box.min.y - 14.0));

        // Verify: much nearer than the box, as the broad neck between the
        // mascot and the panel fills the gap.
        assert!(distance < 10.0, "{distance}");
    }

    #[test]
    fn a_point_in_the_gap_between_the_box_and_a_pill_is_nearer_the_shape_than_either() {
        // Setup SUT
        let staging = Staging::at_rest(
            vec2(500.0, 340.0),
            1,
            Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 800.0)),
            &PanelPlacement { side_margin: 24.0, top_margin: 24.0, bottom_margin: 64.0 },
        );
        let pills_band = staging.pills_band().expect("the staging has pills");
        let pill_rect = Rect::from_min_max(pos2(pills_band.max.x - 130.0, pills_band.min.y), pills_band.max);
        let mascot_distance_field = MascotDistanceField::load();
        let backdrop_distance =
            BackdropDistance::new(&BackdropShape::of(&staging, vec![pill_rect]), &mascot_distance_field);

        // Exercise: halfway between the box's bottom and the pill's top, 5
        // points from each.
        let distance =
            backdrop_distance.distance(pos2(pill_rect.center().x, (staging.panel_box.max.y + pill_rect.min.y) / 2.0));

        // Verify: the smooth union fills the crease between them.
        assert!(distance < 4.0, "{distance}");
    }

    #[test]
    fn a_point_where_the_nose_leaves_the_oval_is_nearer_the_shape_than_either() {
        // Setup SUT
        let staging = Staging::at_rest(
            vec2(500.0, 340.0),
            0,
            Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 800.0)),
            &PanelPlacement { side_margin: 24.0, top_margin: 24.0, bottom_margin: 64.0 },
        );
        let mut backdrop_shape = BackdropShape::of(&staging, Vec::new());
        // Pointing far from the panel, with the long nose.
        let mascot_pose = MascotPose::pointing(pos2(400.0, 200.0), 1.0, 0.0);
        backdrop_shape.mascot_pose = mascot_pose;
        let mascot_distance_field = MascotDistanceField::load();
        let backdrop_distance = BackdropDistance::new(&backdrop_shape, &mascot_distance_field);

        // Exercise: in the mascot's own frame, above the shaft, some 8 points
        // from it and from the oval around the head.
        let shaft_rect = mascot_pose.shaft_rect();
        let local_point = vec2(mascot_pose.body_rect().max.x + 22.0, shaft_rect.min.y - 8.0);
        let distance = backdrop_distance.distance(mascot_pose.overlay_point(local_point));

        // Verify: nearer than the oval and the shaft each are.
        let oval_distance = mascot_distance_field.distance(local_point - mascot_pose.body_rect().min.to_vec2());
        let shaft_distance = rounded_rect_distance(local_point.to_pos2(), shaft_rect, 0.0);
        assert!(distance < oval_distance.min(shaft_distance) - 2.0, "{distance}, {oval_distance}, {shaft_distance}");
    }

    #[test]
    fn a_point_just_inside_the_tail_s_tip_is_within_the_shape() {
        // Setup SUT
        let staging = Staging::at_rest(
            vec2(500.0, 340.0),
            0,
            Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 800.0)),
            &PanelPlacement { side_margin: 24.0, top_margin: 24.0, bottom_margin: 64.0 },
        );
        let mascot_distance_field = MascotDistanceField::load();
        let backdrop_distance = BackdropDistance::new(&BackdropShape::of(&staging, Vec::new()), &mascot_distance_field);

        // Exercise: 4 points in from the tail's rectangle, under its rounded
        // apex, 14 points from its left edge.
        let tail_rect = staging.tail_rect();
        let distance = backdrop_distance.distance(pos2(tail_rect.min.x + 14.0, tail_rect.min.y + 4.0));

        // Verify
        assert_eq!(distance, 0.0);
    }

    #[test]
    fn the_distance_around_a_tilted_nose_is_as_the_nose_s_polygons_gave_it() {
        // Setup SUT
        let staging = Staging::at_rest(
            vec2(500.0, 340.0),
            0,
            Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 800.0)),
            &PanelPlacement { side_margin: 24.0, top_margin: 24.0, bottom_margin: 64.0 },
        );
        let mut backdrop_shape = BackdropShape::of(&staging, Vec::new());
        backdrop_shape.mascot_pose = MascotPose::pointing(pos2(300.0, 300.0), -1.0, 0.5);
        let mascot_distance_field = MascotDistanceField::load();
        let backdrop_distance = BackdropDistance::new(&backdrop_shape, &mascot_distance_field);

        // Exercise: beyond the nose's tip, beside the arrowhead and the shaft,
        // and inside the shaft, where the polygons of the shaft and the arrowhead
        // gave these distances.
        let points_and_expected_distances = [
            (pos2(292.979, 296.165), 8.0),
            (pos2(303.169, 335.916), 13.676),
            (pos2(343.066, 346.317), 13.6417),
            (pos2(389.53, 323.841), 3.4712),
            (pos2(339.491, 321.574), 0.0),
        ];
        let differences: Vec<f32> = points_and_expected_distances
            .iter()
            .map(|&(point, expected_distance)| (backdrop_distance.distance(point) - expected_distance).abs())
            .collect();

        // Verify
        assert!(differences.iter().all(|&difference| difference < 0.01), "{differences:?}");
    }

    #[test]
    fn the_distance_around_a_turning_nose_is_as_the_nose_s_polygons_gave_it() {
        // Setup SUT
        let staging = Staging::at_rest(
            vec2(500.0, 340.0),
            0,
            Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 800.0)),
            &PanelPlacement { side_margin: 24.0, top_margin: 24.0, bottom_margin: 64.0 },
        );
        let mut backdrop_shape = BackdropShape::of(&staging, Vec::new());
        backdrop_shape.mascot_pose = MascotPose::pointing(pos2(300.0, 300.0), 0.5, 0.0);
        let mascot_distance_field = MascotDistanceField::load();
        let backdrop_distance = BackdropDistance::new(&backdrop_shape, &mascot_distance_field);

        // Exercise: beyond the nose's tip, beside the arrowhead and the shaft,
        // and inside the shaft, where the polygons of the shaft and the arrowhead
        // gave these distances.
        let points_and_expected_distances = [
            (pos2(304.0, 300.0), 4.0),
            (pos2(290.0, 330.0), 9.8213),
            (pos2(270.0, 320.0), 7.3666),
            (pos2(255.0, 278.0), 1.4818),
            (pos2(277.5, 300.0), 0.0),
        ];
        let differences: Vec<f32> = points_and_expected_distances
            .iter()
            .map(|&(point, expected_distance)| (backdrop_distance.distance(point) - expected_distance).abs())
            .collect();

        // Verify
        assert!(differences.iter().all(|&difference| difference < 0.01), "{differences:?}");
    }

    #[test]
    fn the_distance_around_the_tail_is_as_its_polygon_gave_it() {
        // Setup SUT
        let staging = Staging::at_rest(
            vec2(500.0, 340.0),
            0,
            Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 800.0)),
            &PanelPlacement { side_margin: 24.0, top_margin: 24.0, bottom_margin: 64.0 },
        );
        let mut backdrop_shape = BackdropShape::of(&staging, Vec::new());
        backdrop_shape.mascot_pose = MascotPose::pointing(pos2(300.0, 300.0), -1.0, 0.5);
        let mascot_distance_field = MascotDistanceField::load();
        let backdrop_distance = BackdropDistance::new(&backdrop_shape, &mascot_distance_field);

        // Exercise: beside the tail, right of it and above its apex, with the
        // mascot far from it, where the general polygon of its triangle gave
        // these distances.
        let points_and_expected_distances =
            [(pos2(1126.0, 374.0), 7.1627), (pos2(1138.0, 380.0), 10.582), (pos2(1110.0, 362.0), 6.0)];
        let differences: Vec<f32> = points_and_expected_distances
            .iter()
            .map(|&(point, expected_distance)| (backdrop_distance.distance(point) - expected_distance).abs())
            .collect();

        // Verify
        assert!(differences.iter().all(|&difference| difference < 0.01), "{differences:?}");
    }
}
