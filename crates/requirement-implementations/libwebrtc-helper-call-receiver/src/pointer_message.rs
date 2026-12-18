use cyrano_ai_support_session::PixelRect;
use serde::Deserialize;

/// A message of the helper on the data channel `pointer`, parsed from
/// the untrusted JSON that their browser sends: `{ "x", "y", "width",
/// "height" }`, the rectangle that they drew in fractions of the video's
/// width and height, empty where they clicked, or `null`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum PointerMessage {
    /// The helper points at this rectangle of the video, in fractions of it.
    At { x_fraction: f64, y_fraction: f64, width_fraction: f64, height_fraction: f64 },
    /// The helper points nowhere.
    Cleared,
}

/// A field it does not know is ignored: the support app deploys ahead of the
/// released desktop apps, and may add one.
#[derive(Deserialize)]
struct PointerFractions {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

impl PointerMessage {
    /// None when the message is not JSON of that shape, or the rectangle is
    /// not within the video.
    pub(crate) fn parse(message: &[u8]) -> Option<PointerMessage> {
        let fractions: Option<PointerFractions> = serde_json::from_slice(message).ok()?;
        let Some(PointerFractions { x, y, width, height }) = fractions else {
            return Some(PointerMessage::Cleared);
        };
        let inside_video = |fraction: f64| (0.0..=1.0).contains(&fraction);
        let within_video = [x, y, width, height, x + width, y + height].into_iter().all(inside_video);
        within_video.then_some(PointerMessage::At {
            x_fraction: x,
            y_fraction: y,
            width_fraction: width,
            height_fraction: height,
        })
    }

    /// What the helper points at, in the pixels of a screenshot of
    /// `width` by `height`. The video is the screenshot scaled down, so a
    /// fraction of one is the same fraction of the other.
    pub(crate) fn pixel_rect(self, width: u32, height: u32) -> Option<PixelRect> {
        match self {
            PointerMessage::At { x_fraction, y_fraction, width_fraction, height_fraction } => {
                let (width, height) = (f64::from(width), f64::from(height));
                Some(PixelRect {
                    x: x_fraction * width,
                    y: y_fraction * height,
                    width: width_fraction * width,
                    height: height_fraction * height,
                })
            }
            PointerMessage::Cleared => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rectangle_parses_into_its_fractions() {
        // Exercise
        let pointer_message = PointerMessage::parse(br#"{"x": 0.25, "y": 0.5, "width": 0.5, "height": 0.25}"#);

        // Verify
        assert_eq!(
            pointer_message,
            Some(PointerMessage::At { x_fraction: 0.25, y_fraction: 0.5, width_fraction: 0.5, height_fraction: 0.25 })
        );
    }

    #[test]
    fn null_parses_into_a_cleared_pointer() {
        // Exercise
        let pointer_message = PointerMessage::parse(b"null");

        // Verify
        assert_eq!(pointer_message, Some(PointerMessage::Cleared));
    }

    #[test]
    fn an_empty_rectangle_at_the_edge_parses() {
        // Exercise
        let pointer_message = PointerMessage::parse(br#"{"x": 0, "y": 1, "width": 0, "height": 0}"#);

        // Verify
        assert_eq!(
            pointer_message,
            Some(PointerMessage::At { x_fraction: 0.0, y_fraction: 1.0, width_fraction: 0.0, height_fraction: 0.0 })
        );
    }

    #[test]
    fn a_rectangle_that_runs_past_the_video_is_rejected() {
        // Exercise
        let pointer_message = PointerMessage::parse(br#"{"x": 0.75, "y": 0.5, "width": 0.5, "height": 0.1}"#);

        // Verify
        assert_eq!(pointer_message, None);
    }

    #[test]
    fn a_negative_width_is_rejected() {
        // Exercise
        let pointer_message = PointerMessage::parse(br#"{"x": 0.5, "y": 0.5, "width": -0.1, "height": 0.1}"#);

        // Verify
        assert_eq!(pointer_message, None);
    }

    #[test]
    fn a_point_without_a_size_is_rejected() {
        // Exercise
        let pointer_message = PointerMessage::parse(br#"{"x": 0.5, "y": 0.5}"#);

        // Verify
        assert_eq!(pointer_message, None);
    }

    #[test]
    fn a_rectangle_with_a_field_added_later_parses() {
        // Exercise
        let pointer_message = PointerMessage::parse(br#"{"x": 0.5, "y": 0.5, "width": 0, "height": 0, "z": 0}"#);

        // Verify
        assert_eq!(
            pointer_message,
            Some(PointerMessage::At { x_fraction: 0.5, y_fraction: 0.5, width_fraction: 0.0, height_fraction: 0.0 })
        );
    }

    #[test]
    fn text_that_is_not_json_is_rejected() {
        // Exercise
        let pointer_message = PointerMessage::parse(b"pointer at the middle");

        // Verify
        assert_eq!(pointer_message, None);
    }

    #[test]
    fn a_rectangle_becomes_the_same_fractions_of_the_screenshot_in_pixels() {
        // Setup SUT
        let pointer_message =
            PointerMessage::At { x_fraction: 0.25, y_fraction: 0.5, width_fraction: 0.5, height_fraction: 0.25 };

        // Exercise
        let pixel_rect = pointer_message.pixel_rect(2880, 1800);

        // Verify
        assert_eq!(pixel_rect, Some(PixelRect { x: 720.0, y: 900.0, width: 1440.0, height: 450.0 }));
    }

    #[test]
    fn a_cleared_pointer_points_at_no_pixel() {
        // Setup SUT
        let pointer_message = PointerMessage::Cleared;

        // Exercise
        let pixel_rect = pointer_message.pixel_rect(2880, 1800);

        // Verify
        assert_eq!(pixel_rect, None);
    }
}
