use eframe::egui::{Vec2, vec2};
use image::ImageFormat;

/// The signed distance from each point around the mascot's body to an oval
/// around it, which `scripts/render-mascot-distance-field.sh` computes from
/// `assets/cyrano-mascot.svg`. The constants below go with that script's and
/// those of the example it runs.
const DISTANCE_FIELD_PNG: &[u8] = include_bytes!("../../../../assets/icons/cyrano-mascot-distance-field.png");
/// A sample per point: the distance to an oval changes smoothly enough that
/// the bilinear interpolation between them is exact to a hundredth of a
/// point.
const SAMPLE_SPACING: f32 = 1.0;
/// The first sample is this far above and to the left of the body's top-left
/// corner, and the last as far below and to the right of its bottom-right
/// corner, in points.
const MARGIN: f32 = 128.0;
/// A sample's 16-bit value is its distance in points plus `INSIDE_DEPTH`, in
/// steps of `1 / STEPS_PER_POINT`: deeper inside than `INSIDE_DEPTH`, the
/// backdrop is as dark as on the contour anyway.
const INSIDE_DEPTH: f32 = 16.0;
const STEPS_PER_POINT: f32 = 64.0;

/// How far the oval reaches beyond the body's rectangle, at most, in points.
pub(crate) const OVAL_OUTSET: f32 = 16.0;
/// How far beyond the oval, at least, the field's distance is exact: within
/// its margin, and within the values that its samples hold.
pub(crate) const EXACT_REACH: f32 = MARGIN - OVAL_OUTSET;

// The samples hold the distances throughout the margin.
const _: () = assert!(u16::MAX as f32 / STEPS_PER_POINT - INSIDE_DEPTH >= MARGIN);

/// The mascot's body's signed distance field, loaded once.
pub(crate) struct MascotDistanceField {
    columns: usize,
    rows: usize,
    /// In points, row after row.
    distances: Vec<f32>,
}

impl MascotDistanceField {
    pub(crate) fn load() -> MascotDistanceField {
        // The PNG is embedded at build time, and the tests decode it.
        let field_image = image::load_from_memory_with_format(DISTANCE_FIELD_PNG, ImageFormat::Png)
            .expect("the embedded distance field is a valid PNG")
            .into_luma16();
        let (columns, rows) = (field_image.width() as usize, field_image.height() as usize);
        let distances =
            field_image.into_raw().into_iter().map(|value| f32::from(value) / STEPS_PER_POINT - INSIDE_DEPTH).collect();
        MascotDistanceField { columns, rows, distances }
    }

    /// The signed distance, in points, from `body_point`, in the body's own
    /// points from its top-left corner, to the oval around the body: negative
    /// inside it. Beyond the field's margin, it is the distance to the field's
    /// edge added to the edge's: never less than the true distance.
    pub(crate) fn distance(&self, body_point: Vec2) -> f32 {
        let sample_position = (body_point + Vec2::splat(MARGIN)) / SAMPLE_SPACING;
        let last_sample = vec2((self.columns - 1) as f32, (self.rows - 1) as f32);
        let within_field = sample_position.clamp(Vec2::ZERO, last_sample);
        let beyond_field = (sample_position - within_field).length() * SAMPLE_SPACING;
        self.interpolated(within_field) + beyond_field
    }

    /// The direction in which the distance from `body_point` grows fastest,
    /// in the body's own frame: away from the contour.
    pub(crate) fn outward_direction(&self, body_point: Vec2) -> Vec2 {
        let step_x = vec2(SAMPLE_SPACING, 0.0);
        let step_y = vec2(0.0, SAMPLE_SPACING);
        let gradient = vec2(
            self.distance(body_point + step_x) - self.distance(body_point - step_x),
            self.distance(body_point + step_y) - self.distance(body_point - step_y),
        );
        // Deeper inside than the field's samples reach, every sample is the
        // same and gives no direction; any will do there, where the backdrop
        // is dark whatever the distance.
        if gradient.length_sq() > 0.0 { gradient.normalized() } else { vec2(1.0, 0.0) }
    }

    /// The field bilinearly interpolated at `sample_position`, within it.
    fn interpolated(&self, sample_position: Vec2) -> f32 {
        let column = (sample_position.x as usize).min(self.columns - 2);
        let row = (sample_position.y as usize).min(self.rows - 2);
        let fraction = sample_position - vec2(column as f32, row as f32);
        let sample = |column: usize, row: usize| self.distances[row * self.columns + column];
        let top = sample(column, row) + (sample(column + 1, row) - sample(column, row)) * fraction.x;
        let bottom = sample(column, row + 1) + (sample(column + 1, row + 1) - sample(column, row + 1)) * fraction.x;
        top + (bottom - top) * fraction.y
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::placement::MascotPose;

    #[test]
    fn the_field_covers_the_body_and_its_margin() {
        // Exercise
        let mascot_distance_field = MascotDistanceField::load();

        // Verify
        let body_size = MascotPose::pointing(eframe::egui::Pos2::ZERO, 1.0, 0.0).body_rect().size();
        let field_size = vec2(
            (mascot_distance_field.columns - 1) as f32 * SAMPLE_SPACING,
            (mascot_distance_field.rows - 1) as f32 * SAMPLE_SPACING,
        );
        let covered_margin = (field_size - body_size) / 2.0;
        assert!(
            (covered_margin.x - MARGIN).abs() < 1.0 && (covered_margin.y - MARGIN).abs() < 1.0,
            "{covered_margin:?}"
        );
    }

    #[test]
    fn a_point_in_the_face_is_inside_the_body() {
        // Setup SUT
        let mascot_distance_field = MascotDistanceField::load();

        // Exercise: at (340, 230) of the SVG, 0.36 points per unit from
        // (8, 8).
        let distance = mascot_distance_field.distance(vec2((340.0 - 8.0) * 0.36, (230.0 - 8.0) * 0.36));

        // Verify
        assert!(distance < 0.0, "{distance}");
    }

    #[test]
    fn a_point_in_the_eye_is_inside_the_body() {
        // Setup SUT
        let mascot_distance_field = MascotDistanceField::load();

        // Exercise: the eye is a hole in the drawing, at (321.6, 195) of the
        // SVG, 0.36 points per unit from (8, 8).
        let distance = mascot_distance_field.distance(vec2((321.6 - 8.0) * 0.36, (195.0 - 8.0) * 0.36));

        // Verify
        assert!(distance < 0.0, "{distance}");
    }

    #[test]
    fn a_point_in_the_notch_under_the_hat_brim_is_inside_the_oval() {
        // Setup SUT
        let mascot_distance_field = MascotDistanceField::load();

        // Exercise: left of the hair, under the brim, in the notch that the
        // oval covers, some 6 points from the drawing.
        let distance = mascot_distance_field.distance(vec2(48.0, 82.0));

        // Verify: deep inside, as in a body without the notch, not outside
        // as with the drawing's own contour.
        assert!(distance < -4.0, "{distance}");
    }

    #[test]
    fn the_oval_stays_within_its_outset_of_the_body() {
        // Setup SUT
        let mascot_distance_field = MascotDistanceField::load();

        // Exercise: around the body's rectangle, as far out as the outset.
        let body_size = MascotPose::pointing(eframe::egui::Pos2::ZERO, 1.0, 0.0).body_rect().size();
        let outset_rect = eframe::egui::Rect::from_min_size(eframe::egui::Pos2::ZERO, body_size).expand(OVAL_OUTSET);
        let ring = (0..400).flat_map(|step| {
            let share = step as f32 / 400.0;
            [
                vec2(outset_rect.min.x + share * outset_rect.width(), outset_rect.min.y),
                vec2(outset_rect.min.x + share * outset_rect.width(), outset_rect.max.y),
                vec2(outset_rect.min.x, outset_rect.min.y + share * outset_rect.height()),
                vec2(outset_rect.max.x, outset_rect.min.y + share * outset_rect.height()),
            ]
        });
        let nearest = ring.map(|point| mascot_distance_field.distance(point)).fold(f32::INFINITY, f32::min);

        // Verify
        assert!(nearest >= 0.0, "{nearest}");
    }

    #[test]
    fn a_point_far_beyond_the_field_is_at_least_as_far_as_the_field_s_edge() {
        // Setup SUT
        let mascot_distance_field = MascotDistanceField::load();

        // Exercise
        let distance = mascot_distance_field.distance(vec2(-500.0, 60.0));

        // Verify
        assert!(distance >= 500.0 - MARGIN, "{distance}");
    }
}
