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
#[cfg(any(target_os = "macos", target_os = "windows"))]
pub(crate) mod recording_microphone_test;
#[cfg(target_os = "windows")]
pub(crate) mod shell_open;
#[cfg(all(target_os = "windows", test))]
pub(crate) mod temporary_registry_key;
pub(crate) mod ureq_provider_key_check;
#[cfg(target_os = "windows")]
pub(crate) mod windows_permissions;
#[cfg(target_os = "windows")]
pub(crate) mod windows_start_at_login;
// Its tests run on macOS too, as they write only in a temporary directory,
// but not on Windows, whose paths are not those of the XDG specifications.
#[cfg(any(target_os = "linux", all(test, unix)))]
pub(crate) mod xdg_start_at_login;
