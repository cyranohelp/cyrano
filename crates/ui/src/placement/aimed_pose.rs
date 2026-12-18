use std::f32::consts::FRAC_PI_3;

use eframe::egui::{Pos2, Rect, Vec2, vec2};

use crate::overlay::RING_RADIUS;
use crate::placement::mascot_pose::{BODY_CENTRE_FROM_NOSE_BASE, MascotPose};

/// From the ring to the tip of the nose.
const TIP_GAP: f32 = 8.0;
/// How far the mascot leans at most to point up or down: further, he would
/// lie on his side.
pub(crate) const MAX_TILT: f32 = FRAC_PI_3;
/// The shortest shaft, between the body and the arrowhead.
const MIN_SHAFT: f32 = 10.0;
/// The facing and the lean follow the nose's aim, which follows where the
/// body puts the nose's base: a few rounds settle all three.
const AIMING_ROUNDS: usize = 6;

/// The mascot with his body's middle at `body_centre`, his nose reaching for
/// the nearest point of `ring`, the ring around the target in the overlay's
/// points, or near it: aiming turns him about his nose's base; `None` when
/// he would have to lean too far, or stands too close to fit his nose.
pub(crate) fn aimed_pose(body_centre: Pos2, ring: Rect) -> Option<MascotPose> {
    let (mut facing, mut tilt) = (if nearest_point(body_centre, ring).x < body_centre.x { -1.0 } else { 1.0 }, 0.0);
    let mut nose_base = body_centre;
    let mut to_ring = Vec2::ZERO;
    for _round in 0..AIMING_ROUNDS {
        nose_base = body_centre - turned(BODY_CENTRE_FROM_NOSE_BASE, facing, tilt);
        to_ring = nearest_point(nose_base, ring) - nose_base;
        // Straight up or down, he cannot point at all.
        if to_ring.x.abs() < f32::EPSILON {
            return None;
        }
        (facing, tilt) = aim(to_ring);
    }
    // The last round's aim may still turn the body a little about the nose's
    // base: the pose follows the aim, and the body stands where it then is.
    let nose_length = to_ring.length() - TIP_GAP;
    if tilt.abs() > MAX_TILT || nose_length < MascotPose::pointing(Pos2::ZERO, 1.0, 0.0).head_length + MIN_SHAFT {
        return None;
    }
    let direction = turned(vec2(1.0, 0.0), facing, tilt);
    Some(MascotPose::reaching(nose_base + direction * nose_length, facing, tilt, nose_length))
}

/// The facing and the lean of a nose pointing along `to_ring`.
fn aim(to_ring: Vec2) -> (f32, f32) {
    let facing = to_ring.x.signum();
    (facing, (to_ring.y * facing).atan2(to_ring.x * facing))
}

/// `local`, a vector of the mascot's own frame, on the overlay.
fn turned(local: Vec2, facing: f32, tilt: f32) -> Vec2 {
    let mirrored = vec2(local.x * facing, local.y);
    let (sin, cos) = tilt.sin_cos();
    vec2(cos * mirrored.x - sin * mirrored.y, sin * mirrored.x + cos * mirrored.y)
}

/// The point of `ring`'s outline, with its rounded corners, nearest to
/// `point`: from inside the ring, on its nearest side.
fn nearest_point(point: Pos2, ring: Rect) -> Pos2 {
    if ring.contains(point) {
        let sides = [
            (point.x - ring.min.x, Pos2::new(ring.min.x, point.y)),
            (ring.max.x - point.x, Pos2::new(ring.max.x, point.y)),
            (point.y - ring.min.y, Pos2::new(point.x, ring.min.y)),
            (ring.max.y - point.y, Pos2::new(point.x, ring.max.y)),
        ];
        return sides
            .into_iter()
            .min_by(|(first, _), (second, _)| first.total_cmp(second))
            .map_or(point, |side| side.1);
    }
    let radius = RING_RADIUS.min(ring.width() / 2.0).min(ring.height() / 2.0);
    let corner_centres = ring.shrink(radius);
    let nearest_centre = corner_centres.clamp(point);
    nearest_centre + (point - nearest_centre).normalized() * radius
}

#[cfg(test)]
mod tests {
    use eframe::egui::pos2;

    use super::*;

    #[test]
    fn a_mascot_beside_the_ring_points_level_at_the_nearest_point_of_its_side() {
        // Exercise
        let mascot_pose = aimed_pose(pos2(800.0, 300.0), Rect::from_min_max(pos2(200.0, 200.0), pos2(500.0, 500.0)));

        // Verify
        let mascot_pose = mascot_pose.unwrap();
        assert_eq!((mascot_pose.facing, mascot_pose.tilt), (-1.0, 0.0));
        assert!(
            (mascot_pose.tip.x - 508.0).abs() < 0.01 && (mascot_pose.body_centre() - pos2(800.0, 300.0)).length() < 0.5
        );
    }

    #[test]
    fn a_mascot_right_under_the_ring_cannot_point_at_it() {
        // Exercise
        let mascot_pose = aimed_pose(pos2(350.0, 800.0), Rect::from_min_max(pos2(200.0, 200.0), pos2(500.0, 500.0)));

        // Verify
        assert_eq!(mascot_pose, None);
    }

    #[test]
    fn a_mascot_below_and_beside_the_ring_leans_towards_its_corner() {
        // Exercise
        let mascot_pose = aimed_pose(pos2(760.0, 720.0), Rect::from_min_max(pos2(200.0, 200.0), pos2(500.0, 500.0)));

        // Verify
        let mascot_pose = mascot_pose.unwrap();
        assert!(
            mascot_pose.facing < 0.0
                && mascot_pose.tilt > 0.0
                && mascot_pose.tip.x > 486.0
                && mascot_pose.tip.y > 486.0
        );
    }
}
