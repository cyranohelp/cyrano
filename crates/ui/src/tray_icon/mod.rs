//! The tray icon and its menu: on macOS tray-icon's, in the menu bar; on
//! Windows tray-icon's, in the notification area, on a thread of its own; on
//! Linux a StatusNotifierItem of ksni's, on a thread of its own.

#[cfg(any(target_os = "macos", target_os = "windows"))]
mod start_tray_icon;
#[cfg(target_os = "linux")]
mod status_notifier_tray;
#[cfg(target_os = "linux")]
mod tray_icon_thread;
mod tray_menu_actions;
mod tray_menu_choice;
mod tray_menu_content;
mod tray_menu_entry;
#[cfg(target_os = "windows")]
mod win32_tray_icon_thread;

#[cfg(target_os = "macos")]
pub(crate) use start_tray_icon::{change_tray_menu, start_tray_icon};
#[cfg(target_os = "linux")]
pub(crate) use tray_icon_thread::TrayIconThread;
pub(crate) use tray_menu_actions::TrayMenuActions;
pub(crate) use tray_menu_content::TrayMenuContent;
#[cfg(target_os = "windows")]
pub(crate) use win32_tray_icon_thread::Win32TrayIconThread as TrayIconThread;
