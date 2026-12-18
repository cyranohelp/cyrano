#[cfg(target_os = "linux")]
mod extension_state;
#[cfg(target_os = "linux")]
mod gnome_shell_extension;
#[cfg(target_os = "linux")]
mod gnome_shell_pointer_observer;

#[cfg(target_os = "linux")]
pub use gnome_shell_pointer_observer::GnomeShellPointerObserver;
