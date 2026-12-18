use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ImageBuffer, Rgba};

/// The longest side of an image sent, in pixels: the guidance model sees no
/// more detail beyond it.
const MAXIMUM_SIDE: f64 = 1920.0;
const JPEG_QUALITY: u8 = 80;

/// The screenshot as the JPEG that is sent: scaled down to the display's
/// points, and further if its longest side is still over the maximum. The
/// model gives its targets in this image's pixels, whose size the query text
/// states, or in thousandths of it, as the target convention says.
pub struct SentScreenshot {
    pub jpeg: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

impl SentScreenshot {
    pub fn of(screenshot: &cyrano_ai_support_session::Screenshot) -> Result<SentScreenshot, String> {
        let rgba_image =
            ImageBuffer::<Rgba<u8>, &[u8]>::from_raw(screenshot.width, screenshot.height, &screenshot.rgba)
                .ok_or("the screenshot has fewer pixels than its size")?;
        let (width, height) = sent_size(screenshot.width, screenshot.height, screenshot.scale_factor);
        let sent_image = image::imageops::resize(&rgba_image, width, height, FilterType::Triangle);
        let rgb_image = DynamicImage::ImageRgba8(sent_image).to_rgb8();
        let mut jpeg = Vec::new();
        JpegEncoder::new_with_quality(&mut jpeg, JPEG_QUALITY)
            .encode_image(&rgb_image)
            .map_err(|error| format!("the screenshot cannot be encoded: {error}"))?;
        Ok(SentScreenshot { jpeg, width, height })
    }
}

/// The width and height sent for a screenshot of `width` by `height` pixels
/// at `scale_factor` pixels per point. It is never enlarged.
fn sent_size(width: u32, height: u32, scale_factor: f64) -> (u32, u32) {
    let longest_side = f64::from(width.max(height));
    let factor = (1.0 / scale_factor).min(MAXIMUM_SIDE / longest_side).min(1.0);
    let scaled = |side: u32| ((f64::from(side) * factor).round() as u32).max(1);
    (scaled(width), scaled(height))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    #[test]
    fn a_retina_screenshot_is_sent_at_the_displays_points() {
        // Exercise and verify
        assert_eq!(sent_size(2880, 1800, 2.0), (1440, 900));
    }

    #[test]
    fn a_screenshot_still_too_large_in_points_is_sent_at_the_maximum_side() {
        // Exercise and verify
        assert_eq!(sent_size(5120, 2880, 2.0), (1920, 1080));
    }

    #[test]
    fn a_screenshot_at_one_pixel_per_point_within_the_maximum_keeps_its_size() {
        // Exercise and verify
        assert_eq!(sent_size(1366, 768, 1.0), (1366, 768));
    }

    #[test]
    fn a_screenshot_is_encoded_as_a_jpeg_of_its_sent_size() {
        // Setup SUT
        let screenshot = cyrano_ai_support_session::Screenshot {
            width: 64,
            height: 40,
            rgba: Arc::from([0x35, 0x59, 0x7A, 0xFF].repeat(64 * 40)),
            scale_factor: 2.0,
        };

        // Exercise
        let sent_screenshot = SentScreenshot::of(&screenshot).unwrap();

        // Verify
        assert_eq!(&sent_screenshot.jpeg[..2], &[0xFF, 0xD8]);
        assert_eq!((sent_screenshot.width, sent_screenshot.height), (32, 20));
    }
}
