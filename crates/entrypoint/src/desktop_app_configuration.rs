use std::path::Path;
use std::sync::Arc;

use cyrano_ai_support_session::{AiSupportSession, Language};
use cyrano_configuration::{Configuration, ConfigurationDirectory, Shortcut, ShortcutMode};
use cyrano_ui::UserInterfaceConfiguration;
use global_hotkey::hotkey::HotKey;

use crate::cloud_client::cloud_client;
use crate::languages::ai_support_session_language;
use crate::real_requirements::real_requirements;

/// What the desktop app runs with, as the configuration under `home` says: a
/// `AiSupportSession` with its requirements, language and additional instructions, and the
/// user interface's part.
pub(crate) struct DesktopAppConfiguration {
    pub(crate) ai_support_session: AiSupportSession,
    pub(crate) user_interface_configuration: UserInterfaceConfiguration,
}

impl DesktopAppConfiguration {
    /// Loads the configuration, with a client of its own: the settings window
    /// may have changed the account.
    pub(crate) fn load(home: &Path) -> Result<DesktopAppConfiguration, String> {
        let cloud_client = Arc::new(cloud_client(home)?);
        let configuration_directory = ConfigurationDirectory::of_home(home);
        let configuration_path = configuration_directory.configuration_file();
        // A missing file is the defaults; one that cannot be read stops the
        // desktop app, as the settings window says that it could not be read.
        let configuration = Configuration::load(&configuration_path, home)?;
        let additional_instructions =
            std::fs::read_to_string(&configuration.additional_instructions_path).unwrap_or_default();
        let requirements = real_requirements(&configuration, &cloud_client, &configuration_directory)
            .map_err(|error| error.to_string())?;
        let language = ai_support_session_language(configuration.language);
        Ok(DesktopAppConfiguration {
            ai_support_session: AiSupportSession::new(
                requirements,
                language,
                additional_instructions,
                configuration.sound_effects,
            ),
            user_interface_configuration: user_interface_configuration(
                configuration.shortcut,
                configuration.shortcut_mode,
                language,
            ),
        })
    }
}

/// The configuration's shortcut, its mode and `language`, in the user
/// interface's types.
pub(crate) fn user_interface_configuration(
    shortcut: Shortcut,
    shortcut_mode: ShortcutMode,
    language: Language,
) -> UserInterfaceConfiguration {
    UserInterfaceConfiguration {
        shortcut: hot_key(shortcut),
        shortcut_mode: match shortcut_mode {
            ShortcutMode::PushToTalk => cyrano_ui::ShortcutMode::PushToTalk,
            ShortcutMode::PressTwice => cyrano_ui::ShortcutMode::PressTwice,
        },
        language,
    }
}

fn hot_key(shortcut: Shortcut) -> HotKey {
    HotKey::new(Some(shortcut.modifiers), shortcut.code)
}
