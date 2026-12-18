//! What the tests against a real GNOME Shell share, which
//! `scripts/gnome-shell-tests.sh` runs in its desktop session: GNOME Shell's
//! pointer, through a virtual device and `org.gnome.Shell.Eval` in unsafe
//! mode; its two virtual monitors, through Mutter's display configuration;
//! its screenshots; the native Wayland window that the harness opens; the
//! desktop portal's dialogs, which they answer from the keyboard, and the
//! keys that they press; and what GNOME keeps of an application's global
//! shortcuts. It supplies no test data. Only tests depend on it.

#[cfg(target_os = "linux")]
mod gnome_global_shortcuts;
#[cfg(target_os = "linux")]
mod gnome_shell;
#[cfg(target_os = "linux")]
mod gnome_shell_monitors;
#[cfg(target_os = "linux")]
mod gnome_shell_screenshot;
#[cfg(target_os = "linux")]
mod held_button;
#[cfg(target_os = "linux")]
mod held_keys;
#[cfg(target_os = "linux")]
mod layout_mode;
#[cfg(target_os = "linux")]
mod native_wayland_window;
#[cfg(target_os = "linux")]
mod portal_dialog;
#[cfg(target_os = "linux")]
mod primary_display_on_stage;

#[cfg(target_os = "linux")]
pub use gnome_global_shortcuts::GnomeGlobalShortcuts;
#[cfg(target_os = "linux")]
pub use gnome_shell::GnomeShell;
#[cfg(target_os = "linux")]
pub use gnome_shell_monitors::{
    FIRST_MONITOR_HEIGHT, FIRST_MONITOR_WIDTH, SECOND_MONITOR_HEIGHT, SECOND_MONITOR_WIDTH,
};
#[cfg(target_os = "linux")]
pub use held_button::HeldButton;
#[cfg(target_os = "linux")]
pub use held_keys::HeldKeys;
#[cfg(target_os = "linux")]
pub use layout_mode::LayoutMode;
#[cfg(target_os = "linux")]
pub use native_wayland_window::NativeWaylandWindow;
#[cfg(target_os = "linux")]
pub use portal_dialog::PortalDialog;
#[cfg(target_os = "linux")]
pub use primary_display_on_stage::PrimaryDisplayOnStage;
