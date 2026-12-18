use libwebrtc::native::yuv_helper;
use libwebrtc::prelude::I420Buffer;

/// The widest video that a remote support session sends: the helper points at
/// the screen, and a wider one would only cost bandwidth.
const MAXIMUM_VIDEO_WIDTH: u32 = 1920;

/// A frame of the screen, `width` by `height` pixels in BGRA, rows of
/// `stride` bytes, as a frame of the screen's video: converted to I420, and
/// scaled down to at most [`MAXIMUM_VIDEO_WIDTH`] pixels wide.
pub(crate) fn screen_video_frame(bgra: &[u8], stride: u32, width: u32, height: u32) -> I420Buffer {
    let mut full_size_frame = I420Buffer::new(width, height);
    let (stride_y, stride_u, stride_v) = full_size_frame.strides();
    let (data_y, data_u, data_v) = full_size_frame.data_mut();
    // libyuv names formats by their order in a little-endian word: its ARGB
    // is BGRA in memory.
    yuv_helper::argb_to_i420(
        bgra,
        stride,
        data_y,
        stride_y,
        data_u,
        stride_u,
        data_v,
        stride_v,
        width as i32,
        height as i32,
    );
    let (video_width, video_height) = video_size(width, height);
    if (video_width, video_height) == (width, height) {
        return full_size_frame;
    }
    full_size_frame.scale(video_width as i32, video_height as i32)
}

/// The size of the video of a screenshot of `width` by `height`: the same,
/// or, for a wider one, scaled to [`MAXIMUM_VIDEO_WIDTH`] with the same
/// aspect ratio and an even height, which video encoders prefer.
pub(crate) fn video_size(width: u32, height: u32) -> (u32, u32) {
    if width <= MAXIMUM_VIDEO_WIDTH {
        return (width, height);
    }
    let scaled_height = f64::from(height) * f64::from(MAXIMUM_VIDEO_WIDTH) / f64::from(width);
    let even_height = ((scaled_height / 2.0).round() as u32 * 2).max(2);
    (MAXIMUM_VIDEO_WIDTH, even_height)
}

#[cfg(test)]
mod tests {
    use libwebrtc::prelude::VideoBuffer;

    use super::*;

    #[test]
    fn a_screenshot_no_wider_than_the_maximum_keeps_its_size() {
        // Exercise
        let size = video_size(1920, 1200);

        // Verify
        assert_eq!(size, (1920, 1200));
    }

    #[test]
    fn a_wider_screenshot_is_scaled_to_the_maximum_width_with_its_aspect_ratio() {
        // Exercise
        let size = video_size(2880, 1800);

        // Verify
        assert_eq!(size, (1920, 1200));
    }

    #[test]
    fn a_scaled_height_is_rounded_to_an_even_number() {
        // Exercise
        let size = video_size(3456, 2234);

        // Verify
        assert_eq!(size, (1920, 1242));
    }

    #[test]
    fn a_red_frame_converts_to_the_luma_and_chroma_of_red() {
        // Setup SUT
        let red_bgra = [0, 0, 255, 255].repeat(4 * 4);

        // Exercise
        let frame = screen_video_frame(&red_bgra, 4 * 4, 4, 4);

        // Verify
        let (data_y, data_u, data_v) = frame.data();
        // BT.601 with limited range, which libyuv converts to: red has a low
        // luma, a low blue difference and the highest red difference.
        assert!(data_y.iter().all(|&luma| luma.abs_diff(82) <= 2), "{data_y:?}");
        assert!(data_u.iter().all(|&blue_difference| blue_difference.abs_diff(90) <= 2), "{data_u:?}");
        assert!(data_v.iter().all(|&red_difference| red_difference.abs_diff(240) <= 2), "{data_v:?}");
    }

    #[test]
    fn a_blue_frame_converts_to_the_luma_and_chroma_of_blue() {
        // Setup SUT
        let blue_bgra = [255, 0, 0, 255].repeat(4 * 4);

        // Exercise
        let frame = screen_video_frame(&blue_bgra, 4 * 4, 4, 4);

        // Verify
        let (data_y, data_u, data_v) = frame.data();
        assert!(data_y.iter().all(|&luma| luma.abs_diff(41) <= 2), "{data_y:?}");
        assert!(data_u.iter().all(|&blue_difference| blue_difference.abs_diff(240) <= 2), "{data_u:?}");
        assert!(data_v.iter().all(|&red_difference| red_difference.abs_diff(110) <= 2), "{data_v:?}");
    }

    #[test]
    fn a_wide_frame_converts_to_a_frame_of_the_video_size() {
        // Setup SUT
        let white_bgra = [255, 255, 255, 255].repeat(3840 * 2160);

        // Exercise
        let frame = screen_video_frame(&white_bgra, 3840 * 4, 3840, 2160);

        // Verify
        assert_eq!((frame.width(), frame.height()), (1920, 1080));
    }
}
