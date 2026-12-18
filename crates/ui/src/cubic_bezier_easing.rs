/// A CSS easing, `cubic-bezier(x1, y1, x2, y2)`, as the canvas's
/// animations use them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CubicBezierEasing {
    pub(crate) x1: f32,
    pub(crate) y1: f32,
    pub(crate) x2: f32,
    pub(crate) y2: f32,
}

impl CubicBezierEasing {
    /// The eased progress at `progress` of the time: the y of the easing
    /// curve where its x is `progress`.
    pub(crate) fn ease(self, progress: f32) -> f32 {
        let bezier =
            |t: f32, p1: f32, p2: f32| 3.0 * (1.0 - t).powi(2) * t * p1 + 3.0 * (1.0 - t) * t * t * p2 + t.powi(3);
        // x grows with t, so bisection finds the t of `progress`.
        let (mut low, mut high) = (0.0_f32, 1.0_f32);
        for _ in 0..24 {
            let middle = (low + high) / 2.0;
            if bezier(middle, self.x1, self.x2) < progress {
                low = middle;
            } else {
                high = middle;
            }
        }
        bezier((low + high) / 2.0, self.y1, self.y2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_easing_starts_at_zero_and_ends_at_one() {
        // Setup SUT
        let easing = CubicBezierEasing { x1: 0.45, y1: 0.0, x2: 0.2, y2: 1.0 };

        // Exercise
        let eased = (easing.ease(0.0), easing.ease(1.0));

        // Verify
        assert!(eased.0.abs() < 1e-4 && (eased.1 - 1.0).abs() < 1e-4);
    }

    #[test]
    fn a_landing_easing_is_past_halfway_at_half_the_time() {
        // Setup SUT
        let easing = CubicBezierEasing { x1: 0.45, y1: 0.0, x2: 0.2, y2: 1.0 };

        // Exercise
        let eased = easing.ease(0.5);

        // Verify
        assert!(eased > 0.5);
    }
}
