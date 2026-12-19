//! The entrypoint: reads the configuration, constructs the requirement
//! implementations, and starts `AiSupportSession` and the user interface.
//!
//! On the first start, with no configuration file, the desktop app opens the
//! setup wizard first, and again at each start until the wizard ends after
//! its first try. It starts once the wizard has saved the configuration for
//! the first try, beside the still open wizard, and applies it again each
//! time the user goes on to the first try. When the wizard asks to restart,
//! the new desktop app opens it again on the preferences, or on screen recording
//! while it is still denied. A desktop app that starts without the
//! wizard opens the settings window on the permissions page when the system
//! has yet to grant one.
//!
//! `cyrano --demo` runs with scripted requirements, but for the real pointer observer,
//! where there is one, and clock. Only one desktop app runs: `cyrano --settings`, the tray menu's settings item,
//! and starting `cyrano` again open the settings window beside the running desktop app,
//! which reloads the configuration when the window closes, keeping its tray icon. When no
//! desktop app runs, `cyrano --settings` opens the settings window and nothing else. When
//! the AI provider cannot guide, as for Cyrano without a signed-in account with a plan
//! and some of this month's allowance left, or for OpenAI without a provider key, the
//! desktop app opens the settings window at start instead of waiting for an AI support
//! session that cannot work; but not after the settings window, which the user has just
//! seen: each AI support session then says what it cannot do. A desktop app that the
//! server no longer serves opens it too, then, on macOS, runs all the same, so that its
//! automatic update can replace it. The settings window can ask
//! to restart the desktop app, after the user grants a permission that the system tells a
//! process only when it starts: a new desktop app then waits for this one to end, and
//! opens the settings window where the user left it.

// A release opens no console window on Windows: started at login or from the
// Start menu, the desktop app sits in the notification area, and writes its
// log. A development build keeps the console of the terminal that runs it.
#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]

mod ai_provider_readiness;
mod cloud_client;
mod cloud_urls;
mod delete_leftover_responses;
mod demo;
mod desktop;
mod desktop_app_arguments;
mod desktop_app_claim;
mod desktop_app_configuration;
mod desktop_app_mode;
#[cfg(target_os = "linux")]
mod desktop_portal_connection;
mod diagnostics;
mod home;
mod languages;
mod native_requirements;
mod platform;
mod primary_display;
mod real_requirements;
mod relaunch;
mod remote_support;
mod restart_desktop_app;
mod run;
#[cfg(any(target_os = "macos", test))]
mod runs_from_applications;
mod settings_window;
mod setup_wizard;
mod start_ai_support_session_thread;
mod window_capabilities;

use std::path::Path;
use std::process::ExitCode;
use std::sync::{Arc, mpsc};

use cyrano_ai_support_session::PublishedState;
use cyrano_configuration::{AiProvider, ConfigurationDirectory, ConfigurationFile};
use cyrano_settings::{SettingsPage, SettingsWindowOutcome, SetupWizardOutcome};

use crate::ai_provider_readiness::{AiProviderReadiness, ai_provider_readiness};
use crate::cloud_client::cloud_client;
use crate::delete_leftover_responses::delete_leftover_responses;
use crate::demo::start_demo::start_demo;
use crate::desktop_app_arguments::{DesktopAppArguments, SETTINGS_PAGE_ARGUMENT, settings_page_argument};
use crate::desktop_app_claim::DesktopAppClaim;
use crate::desktop_app_configuration::DesktopAppConfiguration;
use crate::desktop_app_mode::DesktopAppMode;
use crate::diagnostics::log_file::LogFile;
use crate::home::home;
use crate::restart_desktop_app::{RESTART_EXIT_CODE, restart_desktop_app};
use crate::run::run;
use crate::settings_window::run_settings_window_process::run_settings_window_process;
use crate::settings_window::settings_window_opener::SettingsWindowOpener;
use crate::settings_window::settings_window_requests::settings_window_requests;
use crate::settings_window::start_settings::start_settings;
use crate::settings_window::start_settings_window::start_settings_window;
use crate::setup_wizard::setup_event::SetupEvent;
use crate::setup_wizard::setup_process::{SetupProcess, restart_to_preferences};
use crate::setup_wizard::start_setup_wizard::start_setup_wizard;
use crate::window_capabilities::native_permissions::permission_missing;

fn main() -> ExitCode {
    let desktop_app_arguments = DesktopAppArguments::parse(&std::env::args().skip(1).collect::<Vec<String>>());
    let settings_page = desktop_app_arguments.settings_page.unwrap_or_default();
    let started = match desktop_app_arguments.desktop_app_mode {
        DesktopAppMode::SettingsWindow => start_settings_window(
            settings_page,
            desktop_app_arguments.screen_recording_denied_to_desktop_app,
            desktop_app_arguments.unregistered_shortcut,
            desktop_app_arguments.bound_triggers,
            settings_window_requests(),
        )
        .map(|settings_window_outcome| match settings_window_outcome {
            SettingsWindowOutcome::Closed => ExitCode::SUCCESS,
            SettingsWindowOutcome::RestartRequested => ExitCode::from(RESTART_EXIT_CODE),
        }),
        DesktopAppMode::SetupWizard => start_setup_wizard(
            desktop_app_arguments.setup_page.unwrap_or_default(),
            desktop_app_arguments.screen_recording_denied_to_desktop_app,
        )
        .map(|setup_wizard_outcome| match setup_wizard_outcome {
            SetupWizardOutcome::Closed => ExitCode::SUCCESS,
            SetupWizardOutcome::RestartRequested => ExitCode::from(RESTART_EXIT_CODE),
        }),
        DesktopAppMode::Settings => start_settings(settings_page).map(|()| ExitCode::SUCCESS),
        DesktopAppMode::Demo => start_demo().map(|()| ExitCode::SUCCESS),
        DesktopAppMode::DesktopApp => start(&desktop_app_arguments).map(|()| ExitCode::SUCCESS),
    };
    let exit_code = started.unwrap_or_else(|message| {
        eprintln!("cyrano: {message}");
        ExitCode::FAILURE
    });
    LogFile::finish();
    exit_code
}

/// Starts the desktop app. One that a restart started opens the settings window
/// at the page that `desktop_app_arguments` names.
fn start(desktop_app_arguments: &DesktopAppArguments) -> Result<(), String> {
    let home = home()?;
    let configuration_directory = ConfigurationDirectory::of_home(&home);
    configuration_directory.make_private().unwrap_or_else(|message| eprintln!("cyrano: {message}"));
    let desktop_app_claim = if desktop_app_arguments.restarted {
        DesktopAppClaim::claim_when_released(&configuration_directory)?
    } else {
        let Some(desktop_app_claim) = DesktopAppClaim::try_claim(&configuration_directory)? else {
            // Started again, as from the applications menu, while it runs.
            return DesktopAppClaim::ask_holder_to_open_settings(&configuration_directory);
        };
        desktop_app_claim
    };
    // Only the running desktop app logs, so that no other takes its log.
    LogFile::start(&configuration_directory);
    let mut settings_page = desktop_app_arguments.settings_page;
    let setup_process = match SetupProcess::start_if_unfinished(&home, desktop_app_arguments.setup_page)? {
        Some(setup_process) => match setup_process.next_event() {
            SetupEvent::ConfigurationReady => Some(setup_process),
            SetupEvent::Ended(SetupWizardOutcome::RestartRequested) => {
                drop(desktop_app_claim);
                return restart_to_preferences();
            }
            // Closed before the first try: the next start goes on with it.
            SetupEvent::Ended(SetupWizardOutcome::Closed) => return Ok(()),
        },
        None => None,
    };
    if setup_process.is_none()
        && match readiness(&home)? {
            AiProviderReadiness::Ready => false,
            AiProviderReadiness::NeedsSettings | AiProviderReadiness::DesktopAppOutdated => true,
        }
    {
        match run_settings_window_process(settings_page.take().unwrap_or_default()) {
            Ok(Some(SettingsWindowOutcome::RestartRequested)) => {
                // The new desktop app waits for this one to end.
                drop(desktop_app_claim);
                return restart_desktop_app([
                    SETTINGS_PAGE_ARGUMENT,
                    settings_page_argument(SettingsPage::Permissions),
                ]);
            }
            Ok(Some(SettingsWindowOutcome::Closed) | None) => {}
            Err(message) => eprintln!("cyrano: {message}"),
        }
        match readiness(&home)? {
            AiProviderReadiness::Ready => {}
            // On macOS, only while it runs can its automatic update replace
            // it. On Linux, the package's updates replace it whether it runs
            // or not, and the next start runs the new version.
            AiProviderReadiness::DesktopAppOutdated if cfg!(target_os = "macos") => {}
            AiProviderReadiness::DesktopAppOutdated => {
                return Err("this version of Cyrano is no longer served: update it".to_string());
            }
            AiProviderReadiness::NeedsSettings => {
                return Err("Cyrano needs an AI provider that can guide: an account with a plan and some of this \
                     month's allowance left, or a provider key: see `cyrano --settings`"
                    .to_string());
            }
        }
    }
    // A missing permission is shown at start, rather than left to fail
    // during an AI support session; after the AI provider, which the desktop app needs first.
    if setup_process.is_none() && permission_missing() {
        settings_page.get_or_insert(SettingsPage::Permissions);
    }
    delete_leftover_responses(&home)?;
    // Only now, or another process asking meanwhile would open the settings
    // window first, and the one above would not wait for it to close: it
    // waits in the socket's queue until then.
    let desktop_app_configuration = DesktopAppConfiguration::load(&home)?;
    let (ai_support_session_sender, ai_support_session_receiver) = mpsc::channel();
    let (user_interface_configuration_sender, user_interface_configuration_receiver) = mpsc::channel();
    let settings_window_opener = Arc::new(SettingsWindowOpener {
        home,
        ai_support_sessions: ai_support_session_sender,
        user_interface_configurations: user_interface_configuration_sender,
    });
    desktop_app_claim.open_settings_when_asked(Arc::clone(&settings_window_opener));
    if let Some(setup_process) = setup_process {
        setup_process.apply_configurations(Arc::clone(&settings_window_opener));
    } else if let Some(settings_page) = settings_page {
        settings_window_opener.open(settings_page);
    }
    let published_state = PublishedState::new(desktop_app_configuration.ai_support_session.state());
    // Sparkle would replace a translocated copy, or one on the disk image,
    // which the next start does not run.
    #[cfg(target_os = "macos")]
    match std::env::current_exe() {
        // MacOS, Contents, then the bundle, which runs_from_applications found.
        Ok(executable) if runs_from_applications::runs_from_applications(&executable) => {
            if let Some(app_bundle) = executable.ancestors().nth(3) {
                cyrano_sparkle_update_installer::start_automatic_updates(&published_state, app_bundle);
            }
        }
        Ok(_) => eprintln!("cyrano: automatic updates: off, as Cyrano does not run from /Applications"),
        Err(error) => eprintln!("cyrano: automatic updates: the desktop app's executable: {error}"),
    }
    run(
        desktop_app_configuration,
        published_state,
        Arc::new(move || settings_window_opener.open(SettingsPage::default())),
        ai_support_session_receiver,
        user_interface_configuration_receiver,
    )
}

/// The readiness of the configured AI provider. A configuration file that
/// cannot be read counts as the default AI provider here: loading it stops
/// the desktop app later, as the settings window says that it could not be read.
fn readiness(home: &Path) -> Result<AiProviderReadiness, String> {
    let configuration_path = ConfigurationDirectory::of_home(home).configuration_file();
    let ai_provider: AiProvider = ConfigurationFile::load(&configuration_path)
        .ok()
        .and_then(|configuration_file| configuration_file.ai_provider)
        .unwrap_or_default();
    Ok(ai_provider_readiness(ai_provider, &cloud_client(home)?))
}
