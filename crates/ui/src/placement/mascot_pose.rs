use eframe::egui::{Pos2, Rect, Vec2, pos2, vec2};

/// The mascot's body, as the canvas draws it: the logo without its nose, in
/// points.
const BODY_SIZE: Vec2 = vec2(136.8, 126.7);
/// From the body's top to the axis of the nose.
const NOSE_AXIS_FROM_TOP: f32 = 76.6;
/// As thick as the stub of the nose on the body's face, 30.4 units of the
/// body's drawing at 0.36 points each, so that the shaft joins it smoothly.
const SHAFT_THICKNESS: f32 = 10.94;
/// The eye's middle, from the body's top-left corner.
const EYE_IN_BODY: Vec2 = vec2(112.9, 67.3);
/// The pointing nose's arrowhead, and its whole length on the canvas.
const POINTING_HEAD_LENGTH: f32 = 40.0;
const POINTING_HEAD_HEIGHT: f32 = 54.0;
const POINTING_NOSE_LENGTH: f32 = 110.0;
/// From the nose's base, where it leaves the body, to the body's middle, in
/// the mascot's own frame.
pub(crate) const BODY_CENTRE_FROM_NOSE_BASE: Vec2 =
    vec2(1.0 - BODY_SIZE.x / 2.0, BODY_SIZE.y / 2.0 - NOSE_AXIS_FROM_TOP);
/// The body's height and width, standing level.
pub(crate) const BODY_HEIGHT: f32 = BODY_SIZE.y;
pub(crate) const BODY_WIDTH: f32 = BODY_SIZE.x;
/// The perched mascot's nose tip, from the panel box's top-right corner: the
/// same on a narrower box.
const PERCHED_TIP_OFFSET: Vec2 = vec2(-206.0, -80.1);

/// How the mascot stands: where the tip of his nose is, which way he faces,
/// how far he leans, and how long his nose is.
///
/// His own frame has the tip at the origin and the nose pointing right, with
/// y down; `facing` mirrors it and `tilt` turns it about the tip.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct MascotPose {
    /// The tip of the nose, in the overlay's points.
    pub(crate) tip: Pos2,
    /// 1 when the nose points right, -1 when it points left, and in between
    /// while he turns.
    pub(crate) facing: f32,
    /// Clockwise, in radians.
    pub(crate) tilt: f32,
    pub(crate) shaft_length: f32,
    pub(crate) head_length: f32,
    pub(crate) head_height: f32,
}

impl MascotPose {
    /// Perched on the panel whose box has its top-right corner at
    /// `box_right_top`: facing left, with a short nose.
    pub(crate) fn perched(box_right_top: Pos2) -> MascotPose {
        MascotPose {
            tip: box_right_top + PERCHED_TIP_OFFSET,
            facing: -1.0,
            tilt: 0.0,
            shaft_length: 22.0,
            head_length: 17.5,
            head_height: 24.0,
        }
    }

    /// Pointing at something with the canvas's long nose, its tip at `tip`.
    pub(crate) fn pointing(tip: Pos2, facing: f32, tilt: f32) -> MascotPose {
        MascotPose::reaching(tip, facing, tilt, POINTING_NOSE_LENGTH)
    }

    /// Pointing at something with a nose `nose_length` long, arrowhead
    /// included, its tip at `tip`: it stretches to reach what he points at.
    pub(crate) fn reaching(tip: Pos2, facing: f32, tilt: f32, nose_length: f32) -> MascotPose {
        MascotPose {
            tip,
            facing,
            tilt,
            shaft_length: nose_length - POINTING_HEAD_LENGTH,
            head_length: POINTING_HEAD_LENGTH,
            head_height: POINTING_HEAD_HEIGHT,
        }
    }

    /// The whole nose's length, arrowhead included.
    pub(crate) fn nose_length(&self) -> f32 {
        self.head_length + self.shaft_length
    }

    /// Where the nose leaves the body, on the overlay.
    pub(crate) fn nose_base(&self) -> Pos2 {
        self.overlay_point(vec2(-self.nose_length(), 0.0))
    }

    /// Where a point of the mascot's own frame is on the overlay.
    pub(crate) fn overlay_point(&self, local: Vec2) -> Pos2 {
        let mirrored = vec2(local.x * self.facing, local.y);
        let (sin, cos) = self.tilt.sin_cos();
        self.tip + vec2(cos * mirrored.x - sin * mirrored.y, sin * mirrored.x + cos * mirrored.y)
    }

    /// Where a point of the overlay is in the mascot's own frame, his tilt
    /// undone but still mirrored by `facing`: `overlay_point` undone but for
    /// the mirroring, which a mascot halfway through a turn, of no width,
    /// cannot undo.
    pub(crate) fn untilted_point(&self, overlay_point: Pos2) -> Vec2 {
        let offset = overlay_point - self.tip;
        let (sin, cos) = self.tilt.sin_cos();
        vec2(cos * offset.x + sin * offset.y, -sin * offset.x + cos * offset.y)
    }

    /// The body's rectangle in the mascot's own frame. It overlaps the shaft
    /// by a point, so that no seam shows.
    pub(crate) fn body_rect(&self) -> Rect {
        let right = -(self.head_length + self.shaft_length) + 1.0;
        Rect::from_min_max(
            pos2(right - BODY_SIZE.x, -NOSE_AXIS_FROM_TOP),
            pos2(right, BODY_SIZE.y - NOSE_AXIS_FROM_TOP),
        )
    }

    /// The nose's shaft in the mascot's own frame.
    pub(crate) fn shaft_rect(&self) -> Rect {
        Rect::from_min_max(
            pos2(-(self.head_length + self.shaft_length), -SHAFT_THICKNESS / 2.0),
            pos2(-self.head_length + 0.5, SHAFT_THICKNESS / 2.0),
        )
    }

    /// The nose's arrowhead in the mascot's own frame, ending at the tip.
    pub(crate) fn head_points(&self) -> [Vec2; 3] {
        let half_height = self.head_height / 2.0;
        [vec2(-self.head_length, -half_height), Vec2::ZERO, vec2(-self.head_length, half_height)]
    }

    /// The body's middle, on the overlay.
    pub(crate) fn body_centre(&self) -> Pos2 {
        self.overlay_point(self.body_rect().center().to_vec2())
    }

    /// The eye's middle, on the overlay.
    pub(crate) fn eye(&self) -> Pos2 {
        self.overlay_point(self.body_rect().min.to_vec2() + EYE_IN_BODY)
    }

    /// The overlay's rectangle around the body.
    pub(crate) fn body_bounds(&self) -> Rect {
        self.bounds_of(self.body_rect())
    }

    /// The overlay's rectangle around the nose's arrowhead.
    pub(crate) fn head_bounds(&self) -> Rect {
        Rect::from_points(&self.head_points().map(|head_point| self.overlay_point(head_point)))
    }

    /// The overlay's rectangle around the whole mascot, nose included.
    pub(crate) fn bounds(&self) -> Rect {
        self.body_bounds().union(self.bounds_of(self.shaft_rect())).union(self.head_bounds())
    }

    fn bounds_of(&self, local_rect: Rect) -> Rect {
        let corners =
            [local_rect.left_top(), local_rect.right_top(), local_rect.right_bottom(), local_rect.left_bottom()];
        Rect::from_points(&corners.map(|corner| self.overlay_point(corner.to_vec2())))
    }

    /// The pose `progress` of the way from `self` to `other`.
    pub(crate) fn lerp(&self, other: &MascotPose, progress: f32) -> MascotPose {
        let mix = |from: f32, to: f32| from + (to - from) * progress;
        MascotPose {
            tip: self.tip.lerp(other.tip, progress),
            facing: mix(self.facing, other.facing),
            tilt: mix(self.tilt, other.tilt),
            shaft_length: mix(self.shaft_length, other.shaft_length),
            head_length: mix(self.head_length, other.head_length),
            head_height: mix(self.head_height, other.head_height),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::FRAC_PI_6;

    use super::*;

    #[test]
    fn a_mascot_facing_left_stands_to_the_right_of_the_tip() {
        // Setup SUT
        let mascot_pose = MascotPose::pointing(pos2(148.0, 288.0), -1.0, 0.0);

        // Exercise
        let body_bounds = mascot_pose.body_bounds();

        // Verify
        assert!(body_bounds.min.x > 148.0);
    }

    #[test]
    fn untilting_a_point_of_a_leaning_mascot_finds_it_in_his_mirrored_frame() {
        // Setup SUT
        let mascot_pose = MascotPose::pointing(pos2(430.0, 170.0), -1.0, FRAC_PI_6);

        // Exercise
        let untilted_point = mascot_pose.untilted_point(mascot_pose.overlay_point(vec2(-120.0, 30.0)));

        // Verify
        assert!((untilted_point - vec2(120.0, 30.0)).length() < 0.001, "{untilted_point:?}");
    }

    #[test]
    fn a_mascot_facing_left_and_leaning_clockwise_points_up_and_to_the_left() {
        // Setup SUT
        let mascot_pose = MascotPose::pointing(pos2(430.0, 170.0), -1.0, FRAC_PI_6);

        // Exercise
        let body_centre = mascot_pose.body_centre();

        // Verify
        assert!(body_centre.x > 430.0 && body_centre.y > 170.0);
    }
}
