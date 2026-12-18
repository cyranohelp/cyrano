use std::ops::ControlFlow;
use std::sync::Arc;
use std::time::{Duration, Instant};

use cyrano_ai_support_session::{RequirementError, ScreenCapturer, Screenshot};
use cyrano_screen_cast::{CastFrame, CursorMode, PrimaryDisplayGeometry, ScreenCastFailure, ScreenCastPortal};

/// How long a new stream may take to give its first frame, which GNOME
/// paints as the stream starts: some 50 to 120 ms.
const FIRST_FRAME_TIMEOUT: Duration = Duration::from_secs(5);

/// Captures the primary display under Wayland, through the desktop portal's
/// screen cast portal: the screenshot portal, which xcap would use, flashes
/// the screen, plays its shutter sound and writes a file at every capture.
///
/// Each capture is a screen cast of its own, closed after its first frame:
/// GNOME shows its screen sharing indicator only while the desktop app looks,
/// and for at least five seconds, which spans the captures of a look and of
/// the screen settling, and the first frame of a new cast is painted after
/// the desktop app was hidden. A cast takes some 10 to 40 ms to start and
/// 50 to 120 ms more to give its frame.
///
/// The first cast may ask the user in the portal's "Share Screen" dialog,
/// whose remembered choice remote support sessions share. Meanwhile the AI
/// support session waits, with the desktop app hidden, and the dialog is all
/// that shows; past the portal's bound on the answer, the look fails, which
/// the AI support session offers to retry.
pub struct ScreenCastPortalScreenCapturer {
    screen_cast_portal: Arc<ScreenCastPortal>,
}

impl ScreenCastPortalScreenCapturer {
    pub fn new(screen_cast_portal: Arc<ScreenCastPortal>) -> Self {
        ScreenCastPortalScreenCapturer { screen_cast_portal }
    }
}

impl ScreenCapturer for ScreenCastPortalScreenCapturer {
    /// A cancelled dialog, or a cast of another display than the primary
    /// one, fails with its own error, whose retry asks again.
    fn capture(&self) -> Result<Screenshot, RequirementError> {
        let (screen_cast, primary_display_geometry) =
            self.screen_cast_portal.cast_primary_display(CursorMode::Hidden).map_err(requirement_error)?;
        let deadline = Instant::now() + FIRST_FRAME_TIMEOUT;
        let mut screenshot = None;
        screen_cast
            .read_frames("Cyrano's screenshot", |cast_frame| {
                if let Some(cast_frame) = cast_frame {
                    screenshot = Some(screenshot_of(&cast_frame, &primary_display_geometry));
                    return ControlFlow::Break(());
                }
                if Instant::now() >= deadline { ControlFlow::Break(()) } else { ControlFlow::Continue(()) }
            })
            .map_err(RequirementError::new)?;
        screenshot.unwrap_or_else(|| {
            Err(RequirementError::new(format!(
                "the screen cast gave no frame within {} s",
                FIRST_FRAME_TIMEOUT.as_secs()
            )))
        })
    }

    /// Never: whether the portal would ask, the desktop app cannot tell
    /// without a cast that may ask, so the AI support session captures at its
    /// first look, with the desktop app hidden.
    fn capture_without_asking(&self) -> Result<Option<Screenshot>, RequirementError> {
        Ok(None)
    }

    /// Nothing leaves a window out of a screen cast.
    fn shows_desktop_app(&self) -> bool {
        true
    }
}

fn requirement_error(screen_cast_failure: ScreenCastFailure) -> RequirementError {
    match screen_cast_failure {
        ScreenCastFailure::NotShared => RequirementError::ScreenNotShared,
        ScreenCastFailure::OtherDisplayShared => RequirementError::OtherScreenShared,
        ScreenCastFailure::Failed(message) => RequirementError::new(message),
    }
}

/// The screenshot of `cast_frame`, which must be in the primary display's
/// own pixels: targets are, and a frame of any other size would put them
/// wrong.
fn screenshot_of(
    cast_frame: &CastFrame<'_>,
    primary_display_geometry: &PrimaryDisplayGeometry,
) -> Result<Screenshot, RequirementError> {
    if (cast_frame.width, cast_frame.height)
        != (primary_display_geometry.pixel_width, primary_display_geometry.pixel_height)
    {
        return Err(RequirementError::new(format!(
            "the screen cast is {}x{}, but the primary display is {}x{} pixels",
            cast_frame.width,
            cast_frame.height,
            primary_display_geometry.pixel_width,
            primary_display_geometry.pixel_height
        )));
    }
    Ok(Screenshot {
        width: cast_frame.width,
        height: cast_frame.height,
        rgba: rgba_of(cast_frame).into(),
        scale_factor: primary_display_geometry.scale,
    })
}

/// The pixels of `cast_frame` in RGBA, opaque: the alpha of a screen means
/// nothing.
fn rgba_of(cast_frame: &CastFrame<'_>) -> Vec<u8> {
    let row_length = cast_frame.width as usize * 4;
    let mut rgba = Vec::with_capacity(row_length * cast_frame.height as usize);
    for row in cast_frame.bgrx.chunks(cast_frame.stride as usize) {
        for pixel in row[..row_length].as_chunks::<4>().0 {
            rgba.extend_from_slice(&[pixel[2], pixel[1], pixel[0], 0xFF]);
        }
    }
    rgba
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blue_green_red_pixels_become_red_green_blue_and_opaque() {
        // Setup SUT
        let bgrx = [0x30, 0x20, 0x10, 0x00, 0x60, 0x50, 0x40, 0x00];
        let cast_frame = CastFrame { width: 2, height: 1, stride: 8, bgrx: &bgrx };

        // Exercise
        let rgba = rgba_of(&cast_frame);

        // Verify
        assert_eq!(rgba, vec![0x10, 0x20, 0x30, 0xFF, 0x40, 0x50, 0x60, 0xFF]);
    }

    #[test]
    fn the_padding_after_each_row_is_left_out() {
        // Setup SUT
        let bgrx = [1, 2, 3, 4, 9, 9, 5, 6, 7, 8];
        let cast_frame = CastFrame { width: 1, height: 2, stride: 6, bgrx: &bgrx };

        // Exercise
        let rgba = rgba_of(&cast_frame);

        // Verify
        assert_eq!(rgba, vec![3, 2, 1, 0xFF, 7, 6, 5, 0xFF]);
    }
}
