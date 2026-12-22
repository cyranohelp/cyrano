//! Sees the user's key presses with the Win32 API, which needs no
//! permission. On other systems this crate has nothing to offer and is never
//! selected.

#[cfg(target_os = "windows")]
mod keyboard_raw_input_listener;
mod win32_key_observer;

pub use win32_key_observer::Win32KeyObserver;
