use std::sync::Arc;
use std::sync::mpsc::Sender;

use cyrano_ai_support_session::Command;

use crate::tray_icon::tray_menu_choice::TrayMenuChoice;

/// What the tray menu's items do.
pub(crate) struct TrayMenuActions {
    /// Takes the commands of the items that start something to the AI
    /// support session.
    pub(crate) commands: Sender<Command>,
    /// Ends the user interface: the quit item sends on it, then calls
    /// `wake`, which makes the user interface act on it.
    pub(crate) quit_sender: Sender<()>,
    pub(crate) wake: Arc<dyn Fn() + Send + Sync>,
    pub(crate) open_settings: Arc<dyn Fn() + Send + Sync>,
}

impl TrayMenuActions {
    /// Does what the item of `tray_menu_choice` does.
    pub(crate) fn choose(&self, tray_menu_choice: TrayMenuChoice) {
        // The AI support session ends only when the program ends, after the
        // windows, and the user interface reads the quit channel until then:
        // a failed send only means that the program is ending.
        match tray_menu_choice {
            TrayMenuChoice::StartAiSupportSession => {
                let _ = self.commands.send(Command::StartAiSupportSession);
            }
            TrayMenuChoice::InstallUpdate => {
                let _ = self.commands.send(Command::InstallUpdate);
            }
            TrayMenuChoice::OpenSettings => (self.open_settings)(),
            TrayMenuChoice::Quit => {
                let _ = self.quit_sender.send(());
                (self.wake)();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use super::*;

    /// Tray menu actions whose commands and quits arrive on the returned
    /// receivers, and whose other actions do nothing.
    fn received_tray_menu_actions() -> (TrayMenuActions, mpsc::Receiver<Command>, mpsc::Receiver<()>) {
        let (commands, command_receiver) = mpsc::channel();
        let (quit_sender, quit_receiver) = mpsc::channel();
        let tray_menu_actions =
            TrayMenuActions { commands, quit_sender, wake: Arc::new(|| {}), open_settings: Arc::new(|| {}) };
        (tray_menu_actions, command_receiver, quit_receiver)
    }

    #[test]
    fn choosing_ask_for_help_starts_an_ai_support_session() {
        // Setup SUT
        let (tray_menu_actions, command_receiver, _quit_receiver) = received_tray_menu_actions();

        // Exercise
        tray_menu_actions.choose(TrayMenuChoice::StartAiSupportSession);

        // Verify
        assert_eq!(command_receiver.try_recv(), Ok(Command::StartAiSupportSession));
    }

    #[test]
    fn choosing_install_the_update_installs_it() {
        // Setup SUT
        let (tray_menu_actions, command_receiver, _quit_receiver) = received_tray_menu_actions();

        // Exercise
        tray_menu_actions.choose(TrayMenuChoice::InstallUpdate);

        // Verify
        assert_eq!(command_receiver.try_recv(), Ok(Command::InstallUpdate));
    }

    #[test]
    fn choosing_quit_ends_the_user_interface() {
        // Setup SUT
        let (tray_menu_actions, _command_receiver, quit_receiver) = received_tray_menu_actions();

        // Exercise
        tray_menu_actions.choose(TrayMenuChoice::Quit);

        // Verify
        assert_eq!(quit_receiver.try_recv(), Ok(()));
    }
}
