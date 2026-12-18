use cyrano_ai_support_session::PixelRect;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::TargetConvention;

/// A target as the model gives it. Nothing in it is trusted yet.
#[derive(Deserialize)]
pub(crate) struct ModelTarget {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

impl ModelTarget {
    /// The target's JSON schema, as strict structured outputs take it:
    /// closed, with every property required.
    pub(crate) fn schema(target_convention: TargetConvention) -> Value {
        let (left_edge_description, top_edge_description) = target_convention.edge_descriptions();
        json!({
            "type": "object",
            "additionalProperties": false,
            "required": ["x", "y", "width", "height"],
            "properties": {
                "x": { "type": "number", "description": left_edge_description },
                "y": { "type": "number", "description": top_edge_description },
                "width": { "type": "number" },
                "height": { "type": "number" }
            }
        })
    }

    /// Clips the target to the space that targets are in, of
    /// `target_space` width and height, and scales it to the screenshot, of
    /// `screenshot_size`.
    pub(crate) fn screenshot_target(
        self,
        target_space: (f64, f64),
        screenshot_size: (u32, u32),
    ) -> Result<PixelRect, String> {
        let (image_width, image_height) = target_space;
        let left = self.x.clamp(0.0, image_width);
        let top = self.y.clamp(0.0, image_height);
        let right = (self.x + self.width).clamp(0.0, image_width);
        let bottom = (self.y + self.height).clamp(0.0, image_height);
        // NaN fails both comparisons, so it is refused here too.
        if !(right - left >= 1.0 && bottom - top >= 1.0) {
            return Err("the target is not inside the screenshot".to_string());
        }
        let horizontal_scale = f64::from(screenshot_size.0) / image_width;
        let vertical_scale = f64::from(screenshot_size.1) / image_height;
        Ok(PixelRect {
            x: left * horizontal_scale,
            y: top * vertical_scale,
            width: (right - left) * horizontal_scale,
            height: (bottom - top) * vertical_scale,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_target_is_scaled_from_the_target_space_to_the_screenshot() {
        // Setup SUT
        let model_target = ModelTarget { x: 100.0, y: 50.0, width: 20.0, height: 10.0 };

        // Exercise
        let target = model_target.screenshot_target((1728.0, 1117.0), (3456, 2234));

        // Verify
        assert_eq!(target, Ok(PixelRect { x: 200.0, y: 100.0, width: 40.0, height: 20.0 }));
    }

    #[test]
    fn a_target_that_overflows_the_target_space_is_clipped_to_it() {
        // Setup SUT
        let model_target = ModelTarget { x: 90.0, y: -10.0, width: 30.0, height: 30.0 };

        // Exercise
        let target = model_target.screenshot_target((100.0, 100.0), (100, 100));

        // Verify
        assert_eq!(target, Ok(PixelRect { x: 90.0, y: 0.0, width: 10.0, height: 20.0 }));
    }

    #[test]
    fn a_target_outside_the_target_space_is_an_error() {
        // Setup SUT
        let model_target = ModelTarget { x: 200.0, y: 10.0, width: 30.0, height: 30.0 };

        // Exercise and verify
        assert!(model_target.screenshot_target((100.0, 100.0), (100, 100)).is_err());
    }
}
