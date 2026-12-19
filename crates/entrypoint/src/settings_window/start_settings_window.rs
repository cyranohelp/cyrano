use std::sync::Arc;
use std::sync::mpsc::Receiver;

use cyrano_configuration::{ConfigurationDirectory, ConfigurationFile, Shortcut};
use cyrano_settings::{
    BoundTriggers, SettingsPage, SettingsWindowCapabilities, SettingsWindowOutcome, SettingsWindowRequest,
    run_settings_window,
};

use crate::cloud_client::cloud_client;
use crate::home::home;
use crate::remote_support::configured_helper_list::ConfiguredHelperList;
use crate::remote_support::relay_url::relay_url;
use crate::settings_window::cloud_client_account::CloudClientAccount;
use crate::settings_window::speech_synthesizer_voice_sample_reader::SpeechSynthesizerVoiceSampleReader;
use crate::window_capabilities::native_permissions::native_permissions;
use crate::window_capabilities::native_start_at_login::native_start_at_login;
use crate::window_capabilities::ureq_provider_key_check::UreqProviderKeyCheck;

/// `screen_recording_denied_to_desktop_app` says that the desktop app that opened the window may
/// not record the screen, `unregistered_shortcut` its shortcut if it does not work,
/// `bound_triggers` those that the desktop bound it to, under Wayland, and
/// `settings_window_requests` what it asks of the window while it is open.
pub(crate) fn start_settings_window(
    settings_page: SettingsPage,
    screen_recording_denied_to_desktop_app: bool,
    unregistered_shortcut: Option<Shortcut>,
    bound_triggers: BoundTriggers,
    settings_window_requests: Receiver<SettingsWindowRequest>,
) -> Result<SettingsWindowOutcome, String> {
    let home = home()?;
    let configuration_directory = ConfigurationDirectory::of_home(&home);
    configuration_directory.make_private().unwrap_or_else(|message| eprintln!("cyrano: {message}"));
    let cloud_client = cloud_client(&home)?;
    // A file that cannot be read pairs through Cyrano's relay server: the window says that it could not be read.
    let configured_relay_url = ConfigurationFile::load(&configuration_directory.configuration_file())
        .ok()
        .and_then(|configuration_file| configuration_file.relay_url);
    let settings_window_capabilities = SettingsWindowCapabilities {
        cloud_account: Arc::new(CloudClientAccount::new(Arc::new(cloud_client))),
        provider_key_check: Arc::new(UreqProviderKeyCheck::new()),
        helper_list: Arc::new(ConfiguredHelperList::new(
            configuration_directory.helpers_file(),
            relay_url(configured_relay_url)?,
        )),
        permissions: native_permissions(screen_recording_denied_to_desktop_app),
        start_at_login: native_start_at_login(&home),
        voice_sample_reader: Arc::new(SpeechSynthesizerVoiceSampleReader),
    };
    run_settings_window(
        home,
        settings_window_capabilities,
        settings_page,
        unregistered_shortcut,
        bound_triggers,
        settings_window_requests,
    )
}
