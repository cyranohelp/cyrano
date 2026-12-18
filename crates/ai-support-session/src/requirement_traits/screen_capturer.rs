use crate::{RequirementError, Screenshot};

pub trait ScreenCapturer: Send {
    /// Captures the whole primary display.
    fn capture(&self) -> Result<Screenshot, RequirementError>;

    /// Captures the whole primary display, unless the system might first ask
    /// the user to let the desktop app see the screen: then none.
    /// The AI support session captures so as it starts, before the user has
    /// said anything, and asks only at its first look.
    fn capture_without_asking(&self) -> Result<Option<Screenshot>, RequirementError> {
        self.capture().map(Some)
    }

    /// Whether a screenshot shows the desktop app's own windows. The AI support session then
    /// hides the desktop app before each capture.
    fn shows_desktop_app(&self) -> bool;
}
