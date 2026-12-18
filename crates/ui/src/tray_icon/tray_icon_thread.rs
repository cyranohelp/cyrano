use std::sync::mpsc::{self, Sender};
use std::thread;
use std::time::{Duration, Instant};

use ksni::blocking::TrayMethods;

use crate::tray_icon::status_notifier_tray::StatusNotifierTray;
use crate::tray_icon::tray_menu_actions::TrayMenuActions;
use crate::tray_icon::tray_menu_content::TrayMenuContent;

/// A change of the tray icon's menu that takes longer than this is logged.
const SLOW_MENU_CHANGE: Duration = Duration::from_secs(1);

/// The tray icon on Linux, on a thread of its own, which owns it. Each change
/// of its menu waits until the tray's D-Bus service has taken it, and that
/// service may itself wait for the panel, as when the panel restarts: the
/// thread of the windows only sends the changes here, so that it never waits
/// with them.
pub(crate) struct TrayIconThread {
    menu_contents: Sender<TrayMenuContent>,
}

impl TrayIconThread {
    /// Puts the desktop app's icon in the notification area, on its thread. A
    /// click on it opens its menu, as `tray_menu_content` says; choosing an
    /// item does what `tray_menu_actions` say. The icon stays until the
    /// returned value is dropped.
    pub(crate) fn start(
        tray_menu_actions: TrayMenuActions,
        tray_menu_content: TrayMenuContent,
    ) -> Result<TrayIconThread, String> {
        let (started_sender, started) = mpsc::channel();
        let (menu_contents, menu_content_receiver) = mpsc::channel::<TrayMenuContent>();
        thread::Builder::new()
            .name("tray-icon".to_string())
            .spawn(move || {
                // Assumed available, the StatusNotifierWatcher may come later,
                // as when the desktop app starts before the panel, and the
                // icon shows then.
                let spawned =
                    StatusNotifierTray::new(tray_menu_actions, tray_menu_content).assume_sni_available(true).spawn();
                let tray_handle = match spawned {
                    Ok(tray_handle) => {
                        let _ = started_sender.send(Ok(()));
                        tray_handle
                    }
                    Err(error) => {
                        let _ = started_sender.send(Err(format!("the tray icon: {error}")));
                        return;
                    }
                };
                // Only the latest content matters.
                while let Ok(menu_content) = menu_content_receiver.recv() {
                    let menu_content = menu_content_receiver.try_iter().last().unwrap_or(menu_content);
                    let change_started = Instant::now();
                    let changed = tray_handle
                        .update(|status_notifier_tray| status_notifier_tray.tray_menu_content = menu_content);
                    if changed.is_none() {
                        eprintln!("cyrano: the tray icon's service has ended");
                        return;
                    }
                    let change_duration = change_started.elapsed();
                    if change_duration >= SLOW_MENU_CHANGE {
                        eprintln!("cyrano: the tray icon's menu took {:.1} s to change", change_duration.as_secs_f32());
                    }
                }
                // The tray icon goes when the user interface ends, here, so
                // that its end waits for nothing either.
                tray_handle.shutdown().wait();
            })
            .map_err(|error| format!("the tray icon's thread: {error}"))?;
        match started.recv() {
            Ok(Ok(())) => Ok(TrayIconThread { menu_contents }),
            Ok(Err(error)) => Err(error),
            Err(_) => Err("the tray icon's thread ended at its start".to_string()),
        }
    }

    /// Shows `tray_menu_content` in the menu and the tooltip, once the thread
    /// gets to it.
    pub(crate) fn change_menu(&self, tray_menu_content: TrayMenuContent) -> Result<(), String> {
        self.menu_contents.send(tray_menu_content).map_err(|_| "the tray icon's thread has ended".to_string())
    }
}
