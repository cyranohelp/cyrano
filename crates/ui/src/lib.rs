//! The panel, the overlay, the tray icon and the shortcut: they draw the
//! AI support session's state and send the user's commands.

#[cfg(target_os = "macos")]
mod appkit;
mod bound_triggers;
mod caution_look;
mod cubic_bezier_easing;
mod desktop_app_scene;
#[cfg(any(target_os = "linux", test))]
mod display_server;
#[cfg(target_os = "linux")]
mod eframe_host;
#[cfg(target_os = "linux")]
mod global_shortcuts_portal;
mod hot_key_shortcut_listener;
#[cfg(target_os = "linux")]
mod keysym_of_code;
mod listened_shortcut;
mod offscreen;
mod overlay;
mod overlay_geometry;
mod panel;
mod placement;
mod placement_gallery;
mod render_scene_image;
mod run_user_interface;
mod shortcut_listener;
mod shortcut_mode;
mod text;
mod theme;
mod tray_icon;
mod tray_icon_and_shortcut;
mod unregistered_shortcut;
mod user_interface_configuration;
#[cfg(target_os = "windows")]
mod win32_host;

pub use bound_triggers::BoundTriggers;
#[cfg(target_os = "linux")]
pub use display_server::DisplayServer;
#[cfg(target_os = "linux")]
pub use eframe_host::gnome_display::GnomeDisplay;
#[cfg(target_os = "linux")]
pub use global_shortcuts_portal::bind_shortcut_once::bind_shortcut_once;
pub use placement_gallery::write_placement_gallery;
pub use render_scene_image::render_scene_image;
pub use run_user_interface::run_user_interface;
pub use shortcut_mode::ShortcutMode;
pub use unregistered_shortcut::unregistered_shortcut;
pub use user_interface_configuration::UserInterfaceConfiguration;
