//! The user interface in windows that the desktop app makes itself with AppKit:
//! the overlay and the panel, as panels that never activate the desktop app, so
//! that a click on them leaves the user's application active.

mod appkit_host;
mod desktop_app_window;
mod display_refresh_link;
mod egui_view;
mod frame_requests;
mod gpu;
mod run_appkit_user_interface;
mod window_setup;

pub(crate) use run_appkit_user_interface::run_appkit_user_interface;
