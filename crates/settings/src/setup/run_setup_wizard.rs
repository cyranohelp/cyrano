use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use eframe::egui::{Vec2, ViewportBuilder, vec2};

use crate::native_window::window_options::window_options;
use crate::setup::setup_app::SetupApp;
use crate::{SetupPage, SetupWizardCapabilities, SetupWizardOutcome};

/// The window's size, the same on every page, so that it never changes
/// while the user goes through them. The tests of `setup_app` check that the
/// preferences fit in it.
pub(crate) const SETUP_WINDOW_SIZE: Vec2 = vec2(680.0, 600.0);

/// Opens the setup wizard on the configuration under `home`, at
/// `setup_page`, and runs it until it closes. Returns how it ended: closed,
/// or asking the desktop app to restart. It must run on the main thread.
pub fn run_setup_wizard(
    home: PathBuf,
    setup_wizard_capabilities: SetupWizardCapabilities,
    setup_page: SetupPage,
) -> Result<SetupWizardOutcome, String> {
    let outcome = Arc::new(Mutex::new(SetupWizardOutcome::Closed));
    let app_outcome = Arc::clone(&outcome);
    // As the canvas draws the wizard: the header moves the window, which has
    // no title bar.
    let viewport = ViewportBuilder::default().with_inner_size(SETUP_WINDOW_SIZE).with_resizable(false);
    eframe::run_native(
        "cyrano-setup",
        window_options(viewport),
        Box::new(move |creation_context| {
            #[cfg(target_os = "windows")]
            crate::native_window::windows_11_frame::windows_11_frame(creation_context);
            Ok(Box::new(SetupApp::new(
                &creation_context.egui_ctx,
                home,
                setup_wizard_capabilities,
                setup_page,
                app_outcome,
            )))
        }),
    )
    .map_err(|error| error.to_string())?;
    Ok(*outcome.lock().unwrap_or_else(PoisonError::into_inner))
}
