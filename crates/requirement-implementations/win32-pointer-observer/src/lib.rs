//! Reads the pointer with the Win32 API, which needs no permission. On other
//! systems this crate has nothing to offer and is never selected.

#[cfg(target_os = "windows")]
mod integrity_hides_buttons;
#[cfg(target_os = "windows")]
mod mouse_buttons;
#[cfg(target_os = "windows")]
mod mouse_raw_input;
#[cfg(target_os = "windows")]
mod raw_input_listener;
mod win32_pointer_observer;

pub use win32_pointer_observer::Win32PointerObserver;
