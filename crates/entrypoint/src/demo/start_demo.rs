use std::sync::{Arc, mpsc};
use std::thread;

use cyrano_ai_support_session::{AiSupportSession, Language, PublishedState};
use cyrano_configuration::{Shortcut, ShortcutMode};
use cyrano_settings::{SettingsPage, SettingsWindowOutcome};

use crate::demo::demo_requirements::demo_requirements;
use crate::desktop_app_configuration::{DesktopAppConfiguration, user_interface_configuration};
use crate::run::run;
use crate::settings_window::run_settings_window_process::run_settings_window_process;

/// Runs the desktop app with scripted requirements. The settings window that its
/// tray menu opens changes nothing in it.
pub(crate) fn start_demo() -> Result<(), String> {
    let requirements = demo_requirements().map_err(|error| error.to_string())?;
    // Italian, like the demo's scripted request and guidance.
    let language = Language::Italian;
    let desktop_app_configuration = DesktopAppConfiguration {
        ai_support_session: AiSupportSession::new(requirements, language, String::new(), true),
        user_interface_configuration: user_interface_configuration(
            Shortcut::DEFAULT,
            ShortcutMode::default(),
            language,
        ),
    };
    let open_settings = Arc::new(|| {
        thread::spawn(|| match run_settings_window_process(SettingsPage::default()) {
            Ok(Some(SettingsWindowOutcome::RestartRequested)) => {
                eprintln!("cyrano: the demo does not restart: start it again");
            }
            Ok(Some(SettingsWindowOutcome::Closed) | None) => {}
            Err(message) => eprintln!("cyrano: {message}"),
        });
    });
    // No AI support session or configuration replaces the first. The
    // configurations' sender is kept until `run` returns, since the end of
    // the configurations ends the user interface.
    let (_user_interface_configuration_sender, user_interface_configurations) = mpsc::channel();
    let published_state = PublishedState::new(desktop_app_configuration.ai_support_session.state());
    run(desktop_app_configuration, published_state, open_settings, mpsc::channel().1, user_interface_configurations)
}
