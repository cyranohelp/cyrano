use global_hotkey::hotkey::HotKey;

use crate::BoundTriggers;
use crate::text::UserInterfaceText;
use crate::tray_icon::tray_menu_choice::TrayMenuChoice;
use crate::tray_icon::tray_menu_entry::TrayMenuEntry;

/// What the tray menu shows: its items, in the language of
/// `user_interface_text`, and the tooltip of its icon.
pub(crate) struct TrayMenuContent {
    /// The shortcut registered, if it is, shown beside its item.
    pub(crate) registered_shortcut: Option<HotKey>,
    /// The trigger that the desktop bound the shortcut to, under Wayland,
    /// shown after the text of its item.
    pub(crate) bound_triggers: BoundTriggers,
    /// Whether an update waits for the user's yes, which the menu then
    /// offers to install.
    pub(crate) update_waiting: bool,
    pub(crate) user_interface_text: &'static UserInterfaceText,
}

impl TrayMenuContent {
    /// The menu's lines: asking for help, then installing the update that
    /// waits for the user's yes, if one does, the settings and quitting.
    pub(crate) fn entries(&self) -> Vec<TrayMenuEntry> {
        let text = self.user_interface_text;
        // GNOME's description of a bound trigger, which no accelerator can
        // show.
        let ask_for_help_text = match &self.bound_triggers.shortcut {
            Some(trigger_description) => format!("{} ({trigger_description})", text.tray_menu_start_ai_support_session),
            None => text.tray_menu_start_ai_support_session.to_string(),
        };
        let install_update = self.update_waiting.then(|| TrayMenuEntry::Item {
            tray_menu_choice: TrayMenuChoice::InstallUpdate,
            text: text.tray_menu_install_update.to_string(),
            shortcut: None,
        });
        [
            TrayMenuEntry::Item {
                tray_menu_choice: TrayMenuChoice::StartAiSupportSession,
                text: ask_for_help_text,
                shortcut: self.registered_shortcut,
            },
            TrayMenuEntry::Separator,
        ]
        .into_iter()
        .chain(install_update)
        .chain([
            TrayMenuEntry::Item {
                tray_menu_choice: TrayMenuChoice::OpenSettings,
                text: text.tray_menu_open_settings.to_string(),
                shortcut: None,
            },
            TrayMenuEntry::Item {
                tray_menu_choice: TrayMenuChoice::Quit,
                text: text.tray_menu_quit.to_string(),
                shortcut: None,
            },
        ])
        .collect()
    }
}

#[cfg(test)]
mod tests {
    use cyrano_ai_support_session::Language;

    use super::*;

    #[test]
    fn the_menu_offers_asking_for_help_the_settings_and_quitting() {
        // Setup SUT
        let tray_menu_content = TrayMenuContent {
            registered_shortcut: None,
            bound_triggers: BoundTriggers::default(),
            update_waiting: false,
            user_interface_text: UserInterfaceText::of(Language::English),
        };

        // Exercise
        let entries = tray_menu_content.entries();

        // Verify
        let choices: Vec<TrayMenuChoice> = entries
            .iter()
            .filter_map(|entry| match entry {
                TrayMenuEntry::Item { tray_menu_choice, .. } => Some(*tray_menu_choice),
                TrayMenuEntry::Separator => None,
            })
            .collect();
        assert_eq!(
            choices,
            vec![TrayMenuChoice::StartAiSupportSession, TrayMenuChoice::OpenSettings, TrayMenuChoice::Quit]
        );
    }

    #[test]
    fn the_menu_offers_installing_a_waiting_update_before_the_settings() {
        // Setup SUT
        let tray_menu_content = TrayMenuContent {
            registered_shortcut: None,
            bound_triggers: BoundTriggers::default(),
            update_waiting: true,
            user_interface_text: UserInterfaceText::of(Language::English),
        };

        // Exercise
        let entries = tray_menu_content.entries();

        // Verify
        let choices: Vec<TrayMenuChoice> = entries
            .iter()
            .filter_map(|entry| match entry {
                TrayMenuEntry::Item { tray_menu_choice, .. } => Some(*tray_menu_choice),
                TrayMenuEntry::Separator => None,
            })
            .collect();
        assert_eq!(
            choices,
            vec![
                TrayMenuChoice::StartAiSupportSession,
                TrayMenuChoice::InstallUpdate,
                TrayMenuChoice::OpenSettings,
                TrayMenuChoice::Quit
            ]
        );
    }

    #[test]
    fn a_bound_trigger_follows_the_text_of_its_item() {
        // Setup SUT
        let tray_menu_content = TrayMenuContent {
            registered_shortcut: None,
            bound_triggers: BoundTriggers { shortcut: Some("Ctrl+Alt+H".to_string()) },
            update_waiting: false,
            user_interface_text: UserInterfaceText::of(Language::English),
        };

        // Exercise
        let entries = tray_menu_content.entries();

        // Verify
        let TrayMenuEntry::Item { text: ask_for_help_text, .. } = &entries[0] else { panic!("{entries:?}") };
        assert!(ask_for_help_text.ends_with(" (Ctrl+Alt+H)"), "{ask_for_help_text}");
    }
}
