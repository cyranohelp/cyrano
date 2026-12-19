use super::SettingsText;
use crate::text::{
    advanced_page_text, ai_provider_page_text, helpers_page_text, memory_page_text, permissions_page_text,
    preferences_page_text, provider_options_text, text_field_menu_text,
};

pub(super) const ENGLISH: SettingsText = SettingsText {
    window_title: "Cyrano settings",
    sidebar_version_template: "Version {version}",
    save: "Save",
    no_changes: "No changes",
    changes_to_save: "Changes to save",
    saved: "Saved",
    not_saved: "Not saved:",
    invalid_shortcut: "the shortcut is not a valid key combination.",
    no_autostart_entry: "no autostart entry starts Cyrano: install it with its package.",
    no_run_value: "Cyrano is not among the startup apps of Windows: reinstall it from cyrano.help.",
    switch_on_in_login_items: "switch Cyrano on in System Settings → General → Login Items.",
    configuration_load_problem: "The settings could not be read, so the form starts empty; saving replaces them.",
    close: "Close",
    ai_provider: &ai_provider_page_text::ENGLISH,
    provider_options: &provider_options_text::ENGLISH,
    preferences: &preferences_page_text::ENGLISH,
    memory: &memory_page_text::ENGLISH,
    helpers: &helpers_page_text::ENGLISH,
    permissions: &permissions_page_text::ENGLISH,
    advanced: &advanced_page_text::ENGLISH,
    text_field_menu: &text_field_menu_text::ENGLISH,
};
