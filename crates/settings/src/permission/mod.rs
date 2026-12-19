//! The system's permissions for the microphone and screen recording, and
//! the test of the microphone; under Wayland, those that the desktop portal
//! asks for.

pub(crate) mod microphone_permission;
pub(crate) mod microphone_test;
pub(crate) mod permissions;
pub(crate) mod permissions_state;
pub(crate) mod place_instruction;
pub(crate) mod portal_permissions;
pub(crate) mod portal_permissions_state;
pub(crate) mod screen_sharing;
