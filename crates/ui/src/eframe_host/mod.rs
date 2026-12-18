//! The host of the windows on Linux: eframe's, made X11 windows, through
//! XWayland under Wayland, and placed over the primary display.

pub(crate) mod above_every_window;
pub(crate) mod eframe_app;
pub(crate) mod frame_watchdog;
pub(crate) mod gnome_display;
pub(crate) mod managed_windows;
pub(crate) mod overlay_size;
pub(crate) mod overlay_visibility;
pub(crate) mod overlay_window;
pub(crate) mod primary_display_in_root_window;
pub(crate) mod raised_windows;
pub(crate) mod randr_monitors;
pub(crate) mod run_eframe_user_interface;
pub(crate) mod watched_gnome_displays;
