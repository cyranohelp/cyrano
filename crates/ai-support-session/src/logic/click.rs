use crate::PixelPoint;

/// A press and release of any of the pointer's buttons.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Click {
    pub(crate) press_position: PixelPoint,
    /// Whether the primary button made it, rather than another, such as the
    /// right one.
    pub(crate) by_primary_button: bool,
}
