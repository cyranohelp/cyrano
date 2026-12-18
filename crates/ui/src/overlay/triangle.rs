use eframe::egui::{Pos2, Vec2};

/// A triangle, ready to measure the distance to it: the backdrop measures it
/// for many texels, so each edge's squared length is inverted once.
pub(crate) struct Triangle {
    corners: [Pos2; 3],
    edges: [Vec2; 3],
    inverse_squared_lengths: [f32; 3],
}

impl Triangle {
    pub(crate) fn new(corners: [Pos2; 3]) -> Triangle {
        let edges = [corners[1] - corners[0], corners[2] - corners[1], corners[0] - corners[2]];
        // A turning mascot's arrowhead has no width halfway through the turn:
        // two of its corners meet, and the edge between them has no length.
        let inverse_squared_lengths = edges.map(|edge| 1.0 / edge.length_sq().max(f32::EPSILON));
        Triangle { corners, edges, inverse_squared_lengths }
    }

    /// The signed distance from `point` to the triangle: negative inside it.
    /// A triangle without area has no inside.
    pub(crate) fn distance(&self, point: Pos2) -> f32 {
        let mut nearest_squared = f32::INFINITY;
        let mut sides = [0.0_f32; 3];
        for (index, side) in sides.iter_mut().enumerate() {
            let edge = self.edges[index];
            let from_corner = point - self.corners[index];
            let along = (from_corner.dot(edge) * self.inverse_squared_lengths[index]).clamp(0.0, 1.0);
            nearest_squared = nearest_squared.min((from_corner - edge * along).length_sq());
            *side = edge.x * from_corner.y - edge.y * from_corner.x;
        }
        let nearest = nearest_squared.sqrt();
        let inside = sides.iter().all(|&side| side > 0.0) || sides.iter().all(|&side| side < 0.0);
        if inside { -nearest } else { nearest }
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::pos2;

    use super::*;

    #[test]
    fn a_point_inside_a_triangle_is_as_far_inside_as_its_nearest_edge() {
        // Setup SUT
        let triangle = Triangle::new([pos2(0.0, 0.0), pos2(10.0, 0.0), pos2(0.0, 10.0)]);

        // Exercise
        let distance = triangle.distance(pos2(2.0, 3.0));

        // Verify
        assert_eq!(distance, -2.0);
    }

    #[test]
    fn a_point_beside_a_triangle_is_as_far_as_its_nearest_edge() {
        // Setup SUT
        let triangle = Triangle::new([pos2(0.0, 0.0), pos2(10.0, 0.0), pos2(0.0, 10.0)]);

        // Exercise
        let distance = triangle.distance(pos2(14.0, 5.0));

        // Verify: from the slanted edge, x + y = 10.
        assert!((distance - 9.0 / 2.0_f32.sqrt()).abs() < 0.001, "{distance}");
    }

    #[test]
    fn a_point_inside_a_triangle_wound_the_other_way_is_inside_it() {
        // Setup SUT
        let triangle = Triangle::new([pos2(0.0, 0.0), pos2(0.0, 10.0), pos2(10.0, 0.0)]);

        // Exercise
        let distance = triangle.distance(pos2(2.0, 3.0));

        // Verify
        assert_eq!(distance, -2.0);
    }

    #[test]
    fn a_point_beside_a_triangle_without_area_is_outside_it() {
        // Setup SUT: two corners meet.
        let triangle = Triangle::new([pos2(0.0, -5.0), pos2(0.0, 0.0), pos2(0.0, -5.0)]);

        // Exercise
        let distance = triangle.distance(pos2(3.0, -2.0));

        // Verify
        assert_eq!(distance, 3.0);
    }
}
