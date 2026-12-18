use std::path::PathBuf;

use cyrano_configuration::{Configuration, ConfigurationDirectory};
use cyrano_screen_cast::{CursorMode, ScreenCastFailure};
use cyrano_settings::{BoundTriggers, PortalPermissions, ScreenSharing};
use cyrano_ui::UserInterfaceConfiguration;

use crate::desktop_app_configuration::user_interface_configuration;
use crate::desktop_portal_connection::desktop_portal_connection;
use crate::languages::ai_support_session_language;
use crate::native_requirements::gnome_screen_cast_portal::gnome_screen_cast_portal;

/// Under Wayland, the setup wizard's binding of the shortcuts and cast of the
/// screen, in its own process, on a connection registered under the desktop
/// app's app ID, as the desktop app's: the desktop portal keeps what the user
/// grants under it, and the restore token goes to the desktop app's file, so
/// that the desktop app asks nothing.
///
/// Known limit: the shortcuts are bound as the configuration under `home`
/// asks when the wizard brings up the dialog; a language chosen afterwards in
/// the wizard's preferences leaves GNOME with the descriptions of the earlier
/// one, as a change of language does in the desktop app.
pub(crate) struct DesktopPortalPermissions {
    pub(crate) home: PathBuf,
}

impl DesktopPortalPermissions {
    /// What the desktop app's user interface takes from the saved
    /// configuration: the keys that it proposes for the shortcut, and the
    /// language of its description.
    fn user_interface_configuration(&self) -> Result<UserInterfaceConfiguration, String> {
        let configuration_directory = ConfigurationDirectory::of_home(&self.home);
        let configuration = Configuration::load(&configuration_directory.configuration_file(), &self.home)?;
        Ok(user_interface_configuration(
            configuration.shortcut,
            configuration.shortcut_mode,
            ai_support_session_language(configuration.language),
        ))
    }
}

impl PortalPermissions for DesktopPortalPermissions {
    fn bind_shortcut(&self) -> Option<BoundTriggers> {
        let bound_triggers = self.user_interface_configuration().and_then(|user_interface_configuration| {
            let connection = desktop_portal_connection().map_err(|error| error.to_string())?;
            cyrano_ui::bind_shortcut_once(&connection, &user_interface_configuration)
        });
        match bound_triggers {
            Ok(cyrano_ui::BoundTriggers { shortcut }) => Some(BoundTriggers { shortcut }),
            Err(error) => {
                eprintln!("cyrano: the setup wizard did not bind the shortcut: {error}");
                None
            }
        }
    }

    /// The cast ends at once: it only had to ask.
    fn share_screen(&self) -> ScreenSharing {
        let cast = gnome_screen_cast_portal(&ConfigurationDirectory::of_home(&self.home))
            .map_err(|error| ScreenCastFailure::Failed(error.to_string()))
            .and_then(|screen_cast_portal| screen_cast_portal.cast_primary_display(CursorMode::Hidden));
        match cast {
            Ok(_) => ScreenSharing::Shared,
            Err(ScreenCastFailure::NotShared) => ScreenSharing::NotShared,
            Err(ScreenCastFailure::OtherDisplayShared) => ScreenSharing::OtherScreenShared,
            Err(ScreenCastFailure::Failed(message)) => {
                eprintln!("cyrano: the setup wizard did not cast the screen: {message}");
                ScreenSharing::NotShared
            }
        }
    }
}
