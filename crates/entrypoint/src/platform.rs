use cyrano_cloud_client::Platform;

/// The system the desktop app is built for, which the server learns from the
/// desktop app's user agent.
#[cfg(target_os = "macos")]
pub(crate) const PLATFORM: Platform = Platform::Macos;
#[cfg(target_os = "linux")]
pub(crate) const PLATFORM: Platform = Platform::Linux;
#[cfg(target_os = "windows")]
pub(crate) const PLATFORM: Platform = Platform::Windows;
