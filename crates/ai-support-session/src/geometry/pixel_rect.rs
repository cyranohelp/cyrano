use crate::PixelPoint;

/// A rectangle in the screenshot's pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PixelRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl PixelRect {
    pub fn contains(&self, point: PixelPoint) -> bool {
        point.x >= self.x && point.x <= self.x + self.width && point.y >= self.y && point.y <= self.y + self.height
    }

    /// The rectangle grown by `margin` on every side.
    pub fn expand(&self, margin: f64) -> PixelRect {
        PixelRect {
            x: self.x - margin,
            y: self.y - margin,
            width: self.width + 2.0 * margin,
            height: self.height + 2.0 * margin,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rectangle_contains_a_point_on_its_edge() {
        // Setup SUT
        let rect = PixelRect { x: 10.0, y: 10.0, width: 20.0, height: 20.0 };

        // Exercise and verify
        assert!(rect.contains(PixelPoint { x: 30.0, y: 15.0 }));
    }

    #[test]
    fn an_expanded_rectangle_contains_a_point_within_the_margin() {
        // Setup SUT
        let rect = PixelRect { x: 10.0, y: 10.0, width: 20.0, height: 20.0 };

        // Exercise and verify
        assert!(rect.expand(5.0).contains(PixelPoint { x: 5.0, y: 35.0 }));
    }

    #[test]
    fn a_rectangle_does_not_contain_a_point_beside_it() {
        // Setup SUT
        let rect = PixelRect { x: 10.0, y: 10.0, width: 20.0, height: 20.0 };

        // Exercise and verify
        assert!(!rect.contains(PixelPoint { x: 31.0, y: 15.0 }));
    }
}
