use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::JoinHandle;

use tray_icon::TrayIcon;
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, MSG, PostThreadMessageW, TranslateMessage, WM_APP, WM_QUIT,
};

use crate::tray_icon::start_tray_icon::{change_tray_menu, start_tray_icon};
use crate::tray_icon::tray_menu_actions::TrayMenuActions;
use crate::tray_icon::tray_menu_content::TrayMenuContent;

/// The message that wakes the tray icon's thread to apply the changes of its
/// menu that wait in its channel. A menu's modal loop drops the messages of
/// a thread, as this one: the loop applies the changes after every message
/// it gets, such as the one that tray-icon posts as the menu closes.
const CHANGE_TRAY_MENU: u32 = WM_APP;

/// The tray icon on Windows, on a thread of its own, with its own message
/// loop, until dropped. Windows runs a tray icon's menu in a modal loop of
/// the thread that shows it: on winit's thread, a change of the menu that
/// came while it was open was lost until the next one.
pub(crate) struct Win32TrayIconThread {
    thread_id: u32,
    menu_contents: Sender<TrayMenuContent>,
    thread: Option<JoinHandle<()>>,
}

impl Win32TrayIconThread {
    /// Puts the desktop app's icon in the notification area, on its thread. A
    /// click on it opens its menu, as `tray_menu_content` says; choosing an
    /// item does what `tray_menu_actions` say. The icon stays until the
    /// returned value is dropped.
    pub(crate) fn start(
        tray_menu_actions: TrayMenuActions,
        tray_menu_content: TrayMenuContent,
    ) -> Result<Win32TrayIconThread, String> {
        let (started_sender, started_receiver) = mpsc::channel();
        let (menu_contents, menu_content_receiver) = mpsc::channel();
        let thread = std::thread::Builder::new()
            .name("tray-icon".to_string())
            .spawn(move || {
                let tray_icon = match start_tray_icon(tray_menu_actions, &tray_menu_content) {
                    Ok(tray_icon) => tray_icon,
                    Err(problem) => {
                        let _ = started_sender.send(Err(problem));
                        return;
                    }
                };
                // SAFETY: a plain query of this thread.
                let _ = started_sender.send(Ok(unsafe { GetCurrentThreadId() }));
                run_messages(&tray_icon, &menu_content_receiver);
            })
            .map_err(|error| format!("the tray icon's thread: {error}"))?;
        let thread_id = started_receiver.recv().map_err(|_| "the tray icon's thread ended".to_string())??;
        Ok(Win32TrayIconThread { thread_id, menu_contents, thread: Some(thread) })
    }

    /// Shows `tray_menu_content` in the menu and the tooltip, on the tray
    /// icon's thread.
    pub(crate) fn change_menu(&self, tray_menu_content: TrayMenuContent) -> Result<(), String> {
        self.menu_contents.send(tray_menu_content).map_err(|_| "the tray icon's thread has ended".to_string())?;
        // SAFETY: a message to the tray icon's thread, whose queue exists
        // since it made the icon's window.
        if unsafe { PostThreadMessageW(self.thread_id, CHANGE_TRAY_MENU, 0, 0) } == 0 {
            return Err(format!("the tray menu: {}", std::io::Error::last_os_error()));
        }
        Ok(())
    }
}

impl Drop for Win32TrayIconThread {
    fn drop(&mut self) {
        // SAFETY: a message to the tray icon's thread, whose queue exists.
        unsafe { PostThreadMessageW(self.thread_id, WM_QUIT, 0, 0) };
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// The tray icon's messages, until it is told to quit, which removes the
/// icon as the thread ends.
fn run_messages(tray_icon: &TrayIcon, menu_contents: &Receiver<TrayMenuContent>) {
    let mut message = MSG::default();
    // SAFETY: a message structure that the loop owns.
    while unsafe { GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) } > 0 {
        // Only the latest content matters.
        if let Some(menu_content) = menu_contents.try_iter().last()
            && let Err(problem) = change_tray_menu(tray_icon, &menu_content)
        {
            eprintln!("cyrano: {problem}");
        }
        // SAFETY: the message that the loop received.
        unsafe {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}
