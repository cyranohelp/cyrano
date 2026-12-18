use cyrano_ai_support_session::{RequirementError, ScreenCapturer, Screenshot};

use crate::primary_monitor::{describe, primary_monitor};

/// Captures the primary display on X11.
#[derive(Default)]
pub struct XcapScreenCapturer;

impl XcapScreenCapturer {
    pub fn new() -> Self {
        XcapScreenCapturer
    }
}

impl ScreenCapturer for XcapScreenCapturer {
    fn capture(&self) -> Result<Screenshot, RequirementError> {
        let monitor = primary_monitor()?;
        let width_in_points = monitor.width().map_err(describe)?;
        let image = monitor.capture_image().map_err(describe)?;
        let (width, height) = image.dimensions();
        Ok(Screenshot {
            width,
            height,
            rgba: image.into_raw().into(),
            scale_factor: f64::from(width) / f64::from(width_in_points),
        })
    }

    /// xcap captures every window on the display, the desktop app's too.
    fn shows_desktop_app(&self) -> bool {
        true
    }
}
