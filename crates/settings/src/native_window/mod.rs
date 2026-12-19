//! What the settings window and the setup wizard ask of the system's
//! windows: how their window opens, and what the desktop app that opened the
//! settings window asks of it.

pub(crate) mod act_on_requests;
#[cfg(any(target_os = "windows", test))]
mod fitted_window_rect;
#[cfg(target_os = "windows")]
mod primary_work_area;
pub(crate) mod settings_window_request;
pub(crate) mod window_options;
#[cfg(target_os = "windows")]
pub(crate) mod windows_11_frame;
