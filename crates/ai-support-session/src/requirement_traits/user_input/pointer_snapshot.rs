use crate::PixelPoint;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointerSnapshot {
    pub position: PixelPoint,
    /// Whether the primary button, the left one of a right-handed mouse, is
    /// down.
    pub primary_button_down: bool,
    /// Whether any other button is down, such as the right one, which opens a
    /// context menu: the user's answer to a step too, though it does not do
    /// what a click of the primary button does.
    pub other_button_down: bool,
}
