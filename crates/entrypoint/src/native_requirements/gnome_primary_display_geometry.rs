use cyrano_ai_support_session::RequirementError;
use cyrano_screen_cast::PrimaryDisplayGeometry;

use crate::primary_display::{describe, primary_monitor};

/// Where GNOME's primary display is now, against which the screen capturer
/// checks its casts: XWayland's RandR names it, as Mutter makes it primary,
/// and Mutter's display configuration places and measures it, as the user
/// interface finds it.
pub(crate) fn gnome_primary_display_geometry() -> Result<PrimaryDisplayGeometry, RequirementError> {
    let connector = primary_monitor()?.name().map_err(describe)?;
    let gnome_display = cyrano_ui::GnomeDisplay::read(&connector).map_err(RequirementError::new)?;
    Ok(PrimaryDisplayGeometry {
        logical_x: gnome_display.logical_x,
        logical_y: gnome_display.logical_y,
        pixel_width: gnome_display.pixel_width,
        pixel_height: gnome_display.pixel_height,
        scale: gnome_display.scale,
    })
}
