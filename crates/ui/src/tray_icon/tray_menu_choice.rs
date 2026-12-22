/// An item of the tray menu that the user may choose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TrayMenuChoice {
    StartAiSupportSession,
    /// While an update waits for the user's yes.
    InstallUpdate,
    OpenSettings,
    Quit,
}

impl TrayMenuChoice {
    /// The ID of its item on macOS and Windows, whatever the item's text, on
    /// which the menu's event handler acts.
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    pub(crate) fn item_id(self) -> &'static str {
        match self {
            TrayMenuChoice::StartAiSupportSession => "start_ai_support_session",
            TrayMenuChoice::InstallUpdate => "install_update",
            TrayMenuChoice::OpenSettings => "open_settings",
            TrayMenuChoice::Quit => "quit",
        }
    }

    /// The choice of the item of `item_id`, or `None` for an item that does
    /// nothing.
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    pub(crate) fn of_item_id(item_id: &str) -> Option<TrayMenuChoice> {
        [
            TrayMenuChoice::StartAiSupportSession,
            TrayMenuChoice::InstallUpdate,
            TrayMenuChoice::OpenSettings,
            TrayMenuChoice::Quit,
        ]
        .into_iter()
        .find(|tray_menu_choice| tray_menu_choice.item_id() == item_id)
    }
}

#[cfg(all(test, any(target_os = "macos", target_os = "windows")))]
mod tests {
    use super::*;

    #[test]
    fn the_item_id_of_asking_for_help_gives_back_asking_for_help() {
        // Exercise
        let tray_menu_choice = TrayMenuChoice::of_item_id(TrayMenuChoice::StartAiSupportSession.item_id());

        // Verify
        assert_eq!(tray_menu_choice, Some(TrayMenuChoice::StartAiSupportSession));
    }

    #[test]
    fn an_unknown_item_id_gives_no_choice() {
        // Exercise
        let tray_menu_choice = TrayMenuChoice::of_item_id("separator");

        // Verify
        assert_eq!(tray_menu_choice, None);
    }
}
