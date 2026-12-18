use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex, PoisonError};

use cyrano_configuration::Shortcut;
use eframe::egui::ViewportBuilder;

use crate::native_window::act_on_requests::act_on_requests;
use crate::native_window::window_options::window_options;
use crate::settings_app::SettingsApp;
use crate::{BoundTriggers, SettingsPage, SettingsWindowCapabilities, SettingsWindowOutcome, SettingsWindowRequest};

/// Opens the settings window on the configuration under `home`, at
/// `settings_page`, and runs it until it closes. It says whether the
/// shortcut is the `unregistered_shortcut`, that of the desktop app if it
/// does not work, and shows the `bound_triggers` in place of the
/// configured shortcut. It does what each of `settings_window_requests` asks:
/// it comes to the front, or closes. Returns how it ended: closed, or asking
/// the desktop app to restart. It must run on the main thread.
pub fn run_settings_window(
    home: PathBuf,
    settings_window_capabilities: SettingsWindowCapabilities,
    settings_page: SettingsPage,
    unregistered_shortcut: Option<Shortcut>,
    bound_triggers: BoundTriggers,
    settings_window_requests: Receiver<SettingsWindowRequest>,
) -> Result<SettingsWindowOutcome, String> {
    let outcome = Arc::new(Mutex::new(SettingsWindowOutcome::Closed));
    let app_outcome = Arc::clone(&outcome);
    // No title bar: the window draws its own frame and close control.
    let viewport =
        ViewportBuilder::default().with_inner_size([920.0, 700.0]).with_decorations(false).with_transparent(true);
    let native_options = window_options(viewport);
    eframe::run_native(
        "cyrano-settings",
        native_options,
        Box::new(move |creation_context| {
            act_on_requests(creation_context.egui_ctx.clone(), settings_window_requests);
            Ok(Box::new(SettingsApp::new(
                &creation_context.egui_ctx,
                home,
                settings_window_capabilities,
                settings_page,
                unregistered_shortcut,
                bound_triggers,
                app_outcome,
            )))
        }),
    )
    .map_err(|error| error.to_string())?;
    Ok(*outcome.lock().unwrap_or_else(PoisonError::into_inner))
}
