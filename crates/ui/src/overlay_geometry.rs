use eframe::egui::{Pos2, Rect};

use crate::overlay::ScreenMapping;

/// Where the overlay is and how it maps to the screenshot, for one frame.
pub(crate) struct OverlayGeometry {
    /// The overlay's rectangle over the primary display, from its top-left
    /// corner.
    pub(crate) screen: Rect,
    /// The overlay's top-left corner, in global points.
    pub(crate) origin: Pos2,
    pub(crate) screen_mapping: ScreenMapping,
}
