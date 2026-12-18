use std::sync::{Arc, mpsc};

use cyrano_ai_support_session::{AiSupportSession, PublishedState};
use cyrano_ui::{UserInterfaceConfiguration, run_user_interface};

use crate::desktop_app_configuration::DesktopAppConfiguration;
use crate::diagnostics::log_published_states::log_published_states;
use crate::diagnostics::logged_command_channel::logged_command_channel;
use crate::start_ai_support_session_thread::start_ai_support_session_thread;

/// Runs `AiSupportSession` on its own thread and the windows on this one, until the
/// user quits. `published_state` starts with the state of `desktop_app_configuration`'s
/// `AiSupportSession`. The tray menu's settings item calls `open_settings`; each
/// `AiSupportSession` and user interface configuration received replaces the running
/// one.
pub(crate) fn run(
    desktop_app_configuration: DesktopAppConfiguration,
    published_state: PublishedState,
    open_settings: Arc<dyn Fn() + Send + Sync>,
    ai_support_sessions: mpsc::Receiver<AiSupportSession>,
    user_interface_configurations: mpsc::Receiver<UserInterfaceConfiguration>,
) -> Result<(), String> {
    let DesktopAppConfiguration { ai_support_session, user_interface_configuration } = desktop_app_configuration;
    log_published_states(&published_state);
    let (command_sender, command_receiver) = logged_command_channel()?;
    start_ai_support_session_thread(
        ai_support_session,
        ai_support_sessions,
        command_receiver,
        published_state.clone(),
    )?;
    run_user_interface(
        published_state,
        command_sender,
        user_interface_configuration,
        user_interface_configurations,
        open_settings,
        #[cfg(target_os = "linux")]
        crate::desktop_portal_connection::user_interface_desktop_portal_connection(),
    )
}
