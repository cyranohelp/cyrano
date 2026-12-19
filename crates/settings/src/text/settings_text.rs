use cyrano_configuration::Language;

use crate::text::{
    AdvancedPageText, AiProviderPageText, HelpersPageText, MemoryPageText, PermissionsPageText, PreferencesPageText,
    ProviderOptionsText, TextFieldMenuText,
};

mod english;
mod french;
mod german;
mod italian;
mod lithuanian;
mod polish;
mod portuguese;
mod spanish;

use english::ENGLISH;
use french::FRENCH;
use german::GERMAN;
use italian::ITALIAN;
use lithuanian::LITHUANIAN;
use polish::POLISH;
use portuguese::PORTUGUESE;
use spanish::SPANISH;

/// The language's own name, the same in every language.
pub(crate) fn language_name(language: Language) -> &'static str {
    match language {
        Language::Italian => "Italiano",
        Language::English => "English",
        Language::Lithuanian => "Lietuvių",
        Language::Spanish => "Español",
        Language::French => "Français",
        Language::German => "Deutsch",
        Language::Portuguese => "Português",
        Language::Polish => "Polski",
    }
}

/// The settings window's fixed text in one language: its own, each page's,
/// and its text fields' menu.
pub(crate) struct SettingsText {
    pub(crate) window_title: &'static str,
    /// Under the window's name: the desktop app's version, which replaces
    /// `{version}`.
    pub(crate) sidebar_version_template: &'static str,
    pub(crate) save: &'static str,
    pub(crate) no_changes: &'static str,
    pub(crate) changes_to_save: &'static str,
    pub(crate) saved: &'static str,
    pub(crate) not_saved: &'static str,
    pub(crate) invalid_shortcut: &'static str,
    /// After `not_saved`, when no autostart entry runs Cyrano, so that
    /// start at login cannot be switched on.
    pub(crate) no_autostart_entry: &'static str,
    /// After `not_saved`, on Windows, when the run key holds no value that
    /// starts Cyrano, which only its setup program writes, so that start at
    /// login cannot be switched on.
    pub(crate) no_run_value: &'static str,
    /// After `not_saved`, when only the user can switch the login item on
    /// again, in the system's settings, which have just opened. They name
    /// System Settings' pages as macOS does in the language.
    pub(crate) switch_on_in_login_items: &'static str,
    pub(crate) configuration_load_problem: &'static str,
    /// The name of the close control of the window, or of the setup wizard,
    /// which shows no text.
    pub(crate) close: &'static str,
    pub(crate) ai_provider: &'static AiProviderPageText,
    pub(crate) provider_options: &'static ProviderOptionsText,
    pub(crate) preferences: &'static PreferencesPageText,
    pub(crate) memory: &'static MemoryPageText,
    pub(crate) helpers: &'static HelpersPageText,
    pub(crate) permissions: &'static PermissionsPageText,
    pub(crate) advanced: &'static AdvancedPageText,
    pub(crate) text_field_menu: &'static TextFieldMenuText,
}

impl SettingsText {
    pub(crate) fn of(language: Language) -> &'static SettingsText {
        match language {
            Language::Italian => &ITALIAN,
            Language::English => &ENGLISH,
            Language::Lithuanian => &LITHUANIAN,
            Language::Spanish => &SPANISH,
            Language::French => &FRENCH,
            Language::German => &GERMAN,
            Language::Portuguese => &PORTUGUESE,
            Language::Polish => &POLISH,
        }
    }
}
