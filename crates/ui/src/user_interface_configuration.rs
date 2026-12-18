use cyrano_ai_support_session::Language;
use global_hotkey::hotkey::HotKey;

use crate::ShortcutMode;

/// What the user interface takes from the configuration: the shortcut that
/// asks for help and how it works, and the language of the panel and the
/// tray menu.
#[derive(Clone, Debug)]
pub struct UserInterfaceConfiguration {
    pub shortcut: HotKey,
    pub shortcut_mode: ShortcutMode,
    pub language: Language,
}
