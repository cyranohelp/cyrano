use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use cyrano_ai_support_session::{Command, PublishedState};
#[cfg(target_os = "macos")]
use tray_icon::TrayIcon;

use crate::shortcut_listener::{RequestedShortcut, ShortcutListener, ShortcutRegistrations, ShortcutSystem};
use crate::text::UserInterfaceText;
#[cfg(not(target_os = "macos"))]
use crate::tray_icon::TrayIconThread;
use crate::tray_icon::{TrayMenuActions, TrayMenuContent};
#[cfg(target_os = "macos")]
use crate::tray_icon::{change_tray_menu, start_tray_icon};
use crate::unregistered_shortcut::set_unregistered_shortcut;
use crate::{BoundTriggers, UserInterfaceConfiguration};

/// The tray icon and the shortcut, which start AI support sessions. Either
/// one is enough, so the desktop app runs as long as one of them works. They
/// stay up while this is held, through every change of the configuration.
/// The tray menu shows the shortcut only while it works, and whether it
/// does not, and the trigger that the desktop bound it to, are kept for the
/// settings window.
pub(crate) struct TrayIconAndShortcut {
    #[cfg(target_os = "macos")]
    tray_icon: Option<TrayIcon>,
    #[cfg(not(target_os = "macos"))]
    tray_icon: Option<TrayIconThread>,
    shortcut_listener: Option<ShortcutListener>,
    shortcut_system: ShortcutSystem,
    published_state: PublishedState,
    commands: Sender<Command>,
    wake: Arc<dyn Fn() + Send + Sync>,
    /// The configurations received, each followed by a call of the tray menu
    /// actions' `wake`, so that the user interface applies them in its next
    /// frame.
    woken_configurations: Receiver<UserInterfaceConfiguration>,
    /// The shortcut last asked for, and the text of the configuration's
    /// language.
    requested_shortcut: RequestedShortcut,
    user_interface_text: &'static UserInterfaceText,
    /// What the tray menu shows and the settings window is told, which they
    /// are told anew when it changes, as when the desktop binds the
    /// shortcut after its dialog.
    shown_registrations: ShortcutRegistrations,
    /// Whether the tray menu shows the item that installs the waiting update.
    shown_update_waiting: bool,
}

impl TrayIconAndShortcut {
    /// Puts up the tray icon, and the shortcut through `shortcut_system`.
    /// The end of `configurations` ends the user interface, as the tray
    /// menu's quit item does.
    pub(crate) fn start(
        commands: &Sender<Command>,
        tray_menu_actions: TrayMenuActions,
        published_state: &PublishedState,
        user_interface_configuration: UserInterfaceConfiguration,
        configurations: Receiver<UserInterfaceConfiguration>,
        shortcut_system: ShortcutSystem,
    ) -> Result<TrayIconAndShortcut, String> {
        let wake = tray_menu_actions.wake.clone();
        let configuration_wake = wake.clone();
        let quit_sender = tray_menu_actions.quit_sender.clone();
        let (woken_configuration_sender, woken_configurations) = mpsc::channel();
        thread::spawn(move || {
            for configuration in configurations {
                if woken_configuration_sender.send(configuration).is_err() {
                    return;
                }
                configuration_wake();
            }
            let _ = quit_sender.send(());
            configuration_wake();
        });
        let requested_shortcut = requested_shortcut_of(&user_interface_configuration);
        let user_interface_text = UserInterfaceText::of(user_interface_configuration.language);
        let mut shortcut_listener =
            ShortcutListener::start(&shortcut_system, published_state.clone(), commands.clone(), wake.clone());
        let shortcut_registration = match &mut shortcut_listener {
            Ok(shortcut_listener) => shortcut_listener.change(requested_shortcut, user_interface_text),
            Err(error) => Err(error.clone()),
        };
        let shown_registrations = registrations(shortcut_listener.as_ref().ok(), requested_shortcut);
        keep_for_the_settings_window(&shown_registrations);
        let shown_update_waiting = published_state.current().update_waiting;
        let tray_menu_content = TrayMenuContent {
            registered_shortcut: shown_registrations.shown_shortcut,
            bound_triggers: shown_registrations.bound_triggers.clone(),
            update_waiting: shown_update_waiting,
            user_interface_text,
        };
        #[cfg(target_os = "macos")]
        let tray_icon = start_tray_icon(tray_menu_actions, &tray_menu_content);
        #[cfg(not(target_os = "macos"))]
        let tray_icon = TrayIconThread::start(tray_menu_actions, tray_menu_content);
        match (tray_icon, shortcut_registration) {
            (Err(tray_icon_error), Err(shortcut_error)) => {
                Err(format!("nothing can start an AI support session: {tray_icon_error}; {shortcut_error}"))
            }
            (tray_icon, shortcut_registration) => {
                for error in [tray_icon.as_ref().err(), shortcut_registration.as_ref().err()].into_iter().flatten() {
                    eprintln!("cyrano: {error}");
                }
                Ok(TrayIconAndShortcut {
                    tray_icon: tray_icon.ok(),
                    shortcut_listener: shortcut_listener.ok(),
                    shortcut_system,
                    published_state: published_state.clone(),
                    commands: commands.clone(),
                    wake,
                    woken_configurations,
                    requested_shortcut,
                    user_interface_text,
                    shown_registrations,
                    shown_update_waiting,
                })
            }
        }
    }

    /// Applies the latest configuration received, if any, to the tray menu
    /// and the shortcut, and returns the text of its language for the
    /// windows; and shows what became of the shortcut, where it changed. On
    /// macOS it must be called on the main thread.
    pub(crate) fn apply_new_configuration(&mut self) -> Option<&'static UserInterfaceText> {
        let new_configuration = self.woken_configurations.try_iter().last();
        if let Some(new_configuration) = &new_configuration {
            self.requested_shortcut = requested_shortcut_of(new_configuration);
            self.user_interface_text = UserInterfaceText::of(new_configuration.language);
            self.change_shortcut();
        }
        let current_registrations = registrations(self.shortcut_listener.as_ref(), self.requested_shortcut);
        let update_waiting = self.published_state.current().update_waiting;
        if new_configuration.is_some()
            || current_registrations != self.shown_registrations
            || update_waiting != self.shown_update_waiting
        {
            keep_for_the_settings_window(&current_registrations);
            let tray_menu_content = TrayMenuContent {
                registered_shortcut: current_registrations.shown_shortcut,
                bound_triggers: current_registrations.bound_triggers.clone(),
                update_waiting,
                user_interface_text: self.user_interface_text,
            };
            if let Some(tray_icon) = &self.tray_icon
                && let Err(error) = change_menu(tray_icon, tray_menu_content)
            {
                eprintln!("cyrano: {error}");
            }
            self.shown_registrations = current_registrations;
            self.shown_update_waiting = update_waiting;
        }
        new_configuration.map(|_| self.user_interface_text)
    }

    fn change_shortcut(&mut self) {
        let (requested_shortcut, user_interface_text) = (self.requested_shortcut, self.user_interface_text);
        let shortcut_change = match &mut self.shortcut_listener {
            Some(shortcut_listener) => shortcut_listener.change(requested_shortcut, user_interface_text),
            // The system of the shortcut, which failed, may work now.
            None => ShortcutListener::start(
                &self.shortcut_system,
                self.published_state.clone(),
                self.commands.clone(),
                self.wake.clone(),
            )
            .and_then(|shortcut_listener| {
                self.shortcut_listener.insert(shortcut_listener).change(requested_shortcut, user_interface_text)
            }),
        };
        if let Err(error) = shortcut_change {
            eprintln!("cyrano: {error}");
        }
    }
}

/// Shows `tray_menu_content` in the tray icon's menu anew: on macOS at
/// once, elsewhere on the tray icon's thread.
#[cfg(target_os = "macos")]
fn change_menu(tray_icon: &TrayIcon, tray_menu_content: TrayMenuContent) -> Result<(), String> {
    change_tray_menu(tray_icon, &tray_menu_content)
}

#[cfg(not(target_os = "macos"))]
fn change_menu(tray_icon_thread: &TrayIconThread, tray_menu_content: TrayMenuContent) -> Result<(), String> {
    tray_icon_thread.change_menu(tray_menu_content)
}

/// What became of `requested_shortcut` with `shortcut_listener`: it does
/// not work without one.
fn registrations(
    shortcut_listener: Option<&ShortcutListener>,
    requested_shortcut: RequestedShortcut,
) -> ShortcutRegistrations {
    shortcut_listener.map_or_else(
        || ShortcutRegistrations {
            shown_shortcut: None,
            unregistered_shortcut: requested_shortcut.unregistered(None),
            bound_triggers: BoundTriggers::default(),
        },
        |shortcut_listener| shortcut_listener.registrations(requested_shortcut),
    )
}

/// Keeps what became of the shortcut for the settings window, which the
/// desktop app tells when it opens it.
fn keep_for_the_settings_window(shortcut_registrations: &ShortcutRegistrations) {
    set_unregistered_shortcut(shortcut_registrations.unregistered_shortcut);
    shortcut_registrations.bound_triggers.clone().keep_for_the_settings_window();
}

/// The shortcut of `user_interface_configuration`.
fn requested_shortcut_of(user_interface_configuration: &UserInterfaceConfiguration) -> RequestedShortcut {
    RequestedShortcut {
        shortcut: user_interface_configuration.shortcut,
        shortcut_mode: user_interface_configuration.shortcut_mode,
    }
}
