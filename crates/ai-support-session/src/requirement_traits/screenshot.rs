use std::fmt;
use std::sync::Arc;

/// An image of the whole primary display. Its pixels are the coordinate space
/// of targets.
#[derive(Clone, PartialEq)]
pub struct Screenshot {
    pub width: u32,
    pub height: u32,
    /// Row-major RGBA, four bytes per pixel.
    pub rgba: Arc<[u8]>,
    /// Screenshot pixels per display point (2 on a Retina display).
    pub scale_factor: f64,
}

impl fmt::Debug for Screenshot {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Screenshot")
            .field("width", &self.width)
            .field("height", &self.height)
            .field("scale_factor", &self.scale_factor)
            .finish_non_exhaustive()
    }
}
