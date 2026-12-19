//! The host of the windows on Windows: eframe's windows, drawn through wgpu on
//! Direct3D 12, which the host makes, through their handles, windows that
//! never take focus from the application the user works in.

pub(crate) mod adapt_eframe_window;
pub(crate) mod primary_display_rect;
pub(crate) mod run_win32_user_interface;
pub(crate) mod topmost_keeper;
pub(crate) mod transparent_wgpu_configuration;
pub(crate) mod win32_app;
pub(crate) mod windows_of_class;
