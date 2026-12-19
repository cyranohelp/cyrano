use super::SettingsText;
use crate::text::{
    advanced_page_text, ai_provider_page_text, helpers_page_text, memory_page_text, permissions_page_text,
    preferences_page_text, provider_options_text, text_field_menu_text,
};

pub(super) const GERMAN: SettingsText = SettingsText {
    window_title: "Einstellungen von Cyrano",
    sidebar_version_template: "Version {version}",
    save: "Speichern",
    no_changes: "Keine Änderungen",
    changes_to_save: "Ungespeicherte Änderungen",
    saved: "Gespeichert",
    not_saved: "Nicht gespeichert:",
    invalid_shortcut: "Das Tastenkürzel ist keine gültige Tastenkombination.",
    no_autostart_entry: "Kein Autostart-Eintrag startet Cyrano: Installieren Sie es mit seinem Paket.",
    no_run_value: "Cyrano fehlt in den Autostart-Apps von Windows: Installieren Sie es über cyrano.help neu.",
    switch_on_in_login_items: "Aktivieren Sie Cyrano in den Systemeinstellungen → Allgemein → Anmeldeobjekte.",
    configuration_load_problem: "Die Einstellungen konnten nicht gelesen werden, deshalb ist das Formular leer; \
                                 beim Speichern werden sie ersetzt.",
    close: "Schließen",
    ai_provider: &ai_provider_page_text::GERMAN,
    provider_options: &provider_options_text::GERMAN,
    preferences: &preferences_page_text::GERMAN,
    memory: &memory_page_text::GERMAN,
    helpers: &helpers_page_text::GERMAN,
    permissions: &permissions_page_text::GERMAN,
    advanced: &advanced_page_text::GERMAN,
    text_field_menu: &text_field_menu_text::GERMAN,
};
