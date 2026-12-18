use cyrano_ai_support_session::RequirementError;
use cyrano_configuration::ConfigurationDirectory;
use cyrano_screen_cast::ScreenCastPortal;

use crate::desktop_portal_connection::desktop_portal_connection;
use crate::native_requirements::gnome_primary_display_geometry::gnome_primary_display_geometry;

/// The casts of GNOME's primary display, on this process's connection to the
/// desktop portal, with the restore token in `configuration_directory`: the
/// desktop app's for its screenshots and its remote support sessions, and the
/// setup wizard's, whose cast keeps the user's choice for them.
pub(crate) fn gnome_screen_cast_portal(
    configuration_directory: &ConfigurationDirectory,
) -> Result<ScreenCastPortal, RequirementError> {
    Ok(ScreenCastPortal::new(
        desktop_portal_connection()?,
        configuration_directory.screen_cast_restore_token_file(),
        || gnome_primary_display_geometry().map_err(|error| error.to_string()),
    ))
}
