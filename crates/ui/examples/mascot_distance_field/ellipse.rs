use crate::Point;

/// An ellipse: its semi-axes, the first the longer, along its own axes, the
/// first turned by `rotation`, clockwise in a frame whose y goes down.
pub(crate) struct Ellipse {
    centre: Point,
    semi_axes: (f64, f64),
    rotation: f64,
}

impl Ellipse {
    /// The ellipse with the second moments of the convex polygon `hull`, its
    /// inertia ellipse, turned by `rotation_share` of its tilt, and grown
    /// until no vertex of `hull` is farther out than `tip_allowance`.
    pub(crate) fn fitted(hull: &[Point], tip_allowance: f64, rotation_share: f64) -> Ellipse {
        // The polygon's area and its first and second moments, from the
        // triangles between the origin and each edge.
        let (mut area, mut sum_x, mut sum_y, mut sum_xx, mut sum_xy, mut sum_yy) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        for (index, &start) in hull.iter().enumerate() {
            let end = hull[(index + 1) % hull.len()];
            let cross = start.x * end.y - end.x * start.y;
            area += cross / 2.0;
            sum_x += (start.x + end.x) * cross / 6.0;
            sum_y += (start.y + end.y) * cross / 6.0;
            sum_xx += (start.x * start.x + start.x * end.x + end.x * end.x) * cross / 12.0;
            sum_yy += (start.y * start.y + start.y * end.y + end.y * end.y) * cross / 12.0;
            sum_xy +=
                (start.x * end.y + 2.0 * start.x * start.y + 2.0 * end.x * end.y + end.x * start.y) * cross / 24.0;
        }
        let centre = Point { x: sum_x / area, y: sum_y / area };
        let xx = sum_xx / area - centre.x * centre.x;
        let yy = sum_yy / area - centre.y * centre.y;
        let xy = sum_xy / area - centre.x * centre.y;
        // Turned less than 45 degrees off the hull's long axis, the axis
        // along the turn stays the longer, as `signed_distance` needs.
        let rotation = rotation_share * 0.5 * (2.0 * xy).atan2(xx - yy);
        let (sin, cos) = rotation.sin_cos();
        let along = xx * cos * cos + 2.0 * xy * sin * cos + yy * sin * sin;
        let across = xx * sin * sin - 2.0 * xy * sin * cos + yy * cos * cos;
        // A filled ellipse's variance along an axis is a quarter of its
        // semi-axis squared.
        let inertia_semi_axes = (2.0 * along.sqrt(), 2.0 * across.sqrt());
        let scaled = |scale: f64| Ellipse {
            centre,
            semi_axes: (inertia_semi_axes.0 * scale, inertia_semi_axes.1 * scale),
            rotation,
        };
        let farthest_out = |ellipse: &Ellipse| {
            hull.iter().map(|vertex| ellipse.signed_distance(*vertex)).fold(f64::NEG_INFINITY, f64::max)
        };
        // The vertices come nearer as the ellipse grows.
        let (mut smaller, mut larger) = (0.5, 4.0);
        for _ in 0..60 {
            let scale = (smaller + larger) / 2.0;
            if farthest_out(&scaled(scale)) > tip_allowance { smaller = scale } else { larger = scale }
        }
        scaled(larger)
    }

    /// `point` in the ellipse's own frame.
    fn local(&self, point: Point) -> (f64, f64) {
        let (sin, cos) = self.rotation.sin_cos();
        let (dx, dy) = (point.x - self.centre.x, point.y - self.centre.y);
        (cos * dx + sin * dy, -sin * dx + cos * dy)
    }

    /// 1 on the ellipse, less inside it.
    fn radial(&self, point: Point) -> f64 {
        let (x, y) = self.local(point);
        ((x / self.semi_axes.0).powi(2) + (y / self.semi_axes.1).powi(2)).sqrt()
    }

    /// The exact signed distance from `point`, negative inside the ellipse:
    /// the nearest point of the ellipse by Eberly's bisection, in the
    /// quadrant of `point`, from "Distance from a Point to an Ellipse".
    pub(crate) fn signed_distance(&self, point: Point) -> f64 {
        let (x, y) = self.local(point);
        let (major, minor) = self.semi_axes;
        let (along, across) = (x.abs(), y.abs());
        let distance = if across > 0.0 && along > 0.0 {
            let (scaled_along, scaled_across) = (along / major, across / minor);
            let squared_axis_ratio = (major / minor).powi(2);
            let weighted_along = squared_axis_ratio * scaled_along;
            // The nearest point is where a function of a parameter that
            // falls as it grows is 0, between these bounds.
            let outside = scaled_along.powi(2) + scaled_across.powi(2) > 1.0;
            let mut lower = scaled_across - 1.0;
            let mut upper = if outside { weighted_along.hypot(scaled_across) - 1.0 } else { 0.0 };
            let mut parameter = (lower + upper) / 2.0;
            for _ in 0..200 {
                parameter = (lower + upper) / 2.0;
                let value = (weighted_along / (parameter + squared_axis_ratio)).powi(2)
                    + (scaled_across / (parameter + 1.0)).powi(2)
                    - 1.0;
                if value > 0.0 {
                    lower = parameter;
                } else {
                    upper = parameter;
                }
            }
            let nearest_along = squared_axis_ratio * along / (parameter + squared_axis_ratio);
            let nearest_across = across / (parameter + 1.0);
            (nearest_along - along).hypot(nearest_across - across)
        } else if across > 0.0 {
            // On the minor axis: the nearest point is its end.
            (across - minor).abs()
        } else if major * along < major * major - minor * minor {
            // On the major axis, near the centre: the nearest point is off
            // the axis.
            let ratio = major * along / (major * major - minor * minor);
            (major * ratio - along).hypot(minor * (1.0 - ratio * ratio).sqrt())
        } else {
            (along - major).abs()
        };
        if self.radial(point) < 1.0 { -distance } else { distance }
    }
}
