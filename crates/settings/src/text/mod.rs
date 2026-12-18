//! Everything the settings window shows, in each language: the window's own
//! text, and each page's, addressing the reader as the panel does: Italian and
//! Spanish with "tu" and "tú"; Lithuanian, French, German and Portuguese with
//! the polite form; Polish with the informal imperative.

mod advanced_page_text;
mod ai_provider_page_text;
mod helpers_page_text;
mod memory_page_text;
mod permissions_page_text;
mod preferences_page_text;
mod provider_options_text;
mod settings_text;
mod setup_wizard_text;
mod special_key_names;
mod text_field_menu_text;

pub(crate) use advanced_page_text::AdvancedPageText;
pub(crate) use ai_provider_page_text::AiProviderPageText;
pub(crate) use helpers_page_text::{HelpersPageText, SUPPORT_APP_ADDRESS};
pub(crate) use memory_page_text::MemoryPageText;
pub(crate) use permissions_page_text::PermissionsPageText;
pub(crate) use preferences_page_text::PreferencesPageText;
pub(crate) use provider_options_text::ProviderOptionsText;
pub(crate) use settings_text::{SettingsText, language_name};
pub(crate) use setup_wizard_text::SetupWizardText;
pub(crate) use special_key_names::SpecialKeyNames;
pub(crate) use text_field_menu_text::TextFieldMenuText;
