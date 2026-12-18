//! The design system's colours, its typeface, the application icon and the
//! portraits. The panel, the overlay and the settings window take them from
//! here, so that the desktop app and its settings look like one program.

mod app_icon;
mod palette;
mod portrait;
mod typeface;

pub use app_icon::app_icon;
pub use palette::{
    GREEN, INK, OUTLINE, RAISED, RED, SECONDARY_TEXT, SURFACE, TEXT, YELLOW, YELLOW_HOVER, YELLOW_SELECTION,
};
pub use portrait::Portrait;
pub use typeface::Typeface;
