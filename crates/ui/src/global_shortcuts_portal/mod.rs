//! The shortcuts under Wayland, through the desktop portal's global
//! shortcuts portal.

mod bind_requested_shortcuts;
pub(crate) mod bind_shortcut_once;
mod global_shortcuts_session;
mod listen_to_portal_signals;
mod portal_listened_shortcut;
mod portal_request;
pub(crate) mod portal_shortcut_listener;
mod preferred_trigger;
