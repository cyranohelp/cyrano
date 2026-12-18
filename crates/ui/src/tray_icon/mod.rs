//! The tray icon and its menu: on macOS tray-icon's, in the menu bar; on
//! Linux a StatusNotifierItem of ksni's, on a thread of its own.

#[cfg(target_os = "macos")]
mod start_tray_icon;
#[cfg(not(target_os = "macos"))]
mod status_notifier_tray;
#[cfg(not(target_os = "macos"))]
mod tray_icon_thread;
mod tray_menu_actions;
mod tray_menu_choice;
mod tray_menu_content;
mod tray_menu_entry;

#[cfg(target_os = "macos")]
pub(crate) use start_tray_icon::{change_tray_menu, start_tray_icon};
#[cfg(not(target_os = "macos"))]
pub(crate) use tray_icon_thread::TrayIconThread;
pub(crate) use tray_menu_actions::TrayMenuActions;
pub(crate) use tray_menu_content::TrayMenuContent;
