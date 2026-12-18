use global_hotkey::hotkey::HotKey;

use crate::tray_icon::tray_menu_choice::TrayMenuChoice;

/// One line of the tray menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum TrayMenuEntry {
    Item {
        tray_menu_choice: TrayMenuChoice,
        text: String,
        /// The registered shortcut that does the same, which the menu shows
        /// beside the text: greyed on the right on macOS, in brackets after
        /// it on Linux. The global shortcuts do the work, wherever the focus
        /// is, so only a registered one is shown.
        shortcut: Option<HotKey>,
    },
    Separator,
}
