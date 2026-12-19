use std::sync::Arc;

use cyrano_configuration::ConfigurationDirectory;
use cyrano_settings::{SetupPage, SetupWizardCapabilities, SetupWizardOutcome, run_setup_wizard};

use crate::home::home;
use crate::setup_wizard::setup_process::CONFIGURATION_READY_LINE;
use crate::window_capabilities::native_permissions::{native_permissions, native_portal_permissions};
use crate::window_capabilities::ureq_provider_key_check::UreqProviderKeyCheck;

/// Runs the setup wizard in this process, at `setup_page`, telling the
/// desktop app on the standard output each time the configuration is ready for
/// the first try. `screen_recording_denied_to_desktop_app` says that the desktop app
/// that started the wizard may not record the screen.
pub(crate) fn start_setup_wizard(
    setup_page: SetupPage,
    screen_recording_denied_to_desktop_app: bool,
) -> Result<SetupWizardOutcome, String> {
    let home = home()?;
    ConfigurationDirectory::of_home(&home).make_private().unwrap_or_else(|message| eprintln!("cyrano: {message}"));
    let setup_wizard_capabilities = SetupWizardCapabilities {
        provider_key_check: Arc::new(UreqProviderKeyCheck::new()),
        permissions: native_permissions(screen_recording_denied_to_desktop_app),
        portal_permissions: native_portal_permissions(&home),
        configuration_ready: Box::new(|| println!("{CONFIGURATION_READY_LINE}")),
    };
    run_setup_wizard(home, setup_wizard_capabilities, setup_page)
}
