//! What the entrypoint hands the settings window and the setup wizard: the
//! system's permissions, under Wayland those of the desktop portal, start at
//! login and the check of a provider key.

#[cfg(target_os = "linux")]
pub(crate) mod desktop_portal_permissions;
#[cfg(target_os = "macos")]
pub(crate) mod macos_permissions;
#[cfg(target_os = "macos")]
pub(crate) mod macos_start_at_login;
pub(crate) mod native_permissions;
pub(crate) mod native_start_at_login;
#[cfg(target_os = "macos")]
pub(crate) mod recording_microphone_test;
#[cfg(any(target_os = "macos", test))]
pub(crate) mod runs_from_applications;
pub(crate) mod ureq_provider_key_check;
// Its tests run on every system, as they write only in a temporary directory.
#[cfg(any(target_os = "linux", test))]
pub(crate) mod xdg_start_at_login;
