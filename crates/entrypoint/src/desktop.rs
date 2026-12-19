use cyrano_guidance_prompt::Desktop;

/// The desktop the desktop app is built for, which the guidance model's
/// instructions describe.
#[cfg(target_os = "macos")]
pub(crate) const DESKTOP: Desktop = Desktop::Macos;
#[cfg(target_os = "linux")]
pub(crate) const DESKTOP: Desktop = Desktop::Linux;
#[cfg(target_os = "windows")]
pub(crate) const DESKTOP: Desktop = Desktop::Windows;
