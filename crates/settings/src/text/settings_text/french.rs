use super::SettingsText;
use crate::text::{
    advanced_page_text, ai_provider_page_text, helpers_page_text, memory_page_text, permissions_page_text,
    preferences_page_text, provider_options_text, text_field_menu_text,
};

// "Réglages", as macOS names an application's settings in French.
pub(super) const FRENCH: SettingsText = SettingsText {
    window_title: "Réglages de Cyrano",
    sidebar_version_template: "Version {version}",
    save: "Enregistrer",
    no_changes: "Aucune modification",
    changes_to_save: "Modifications à enregistrer",
    saved: "Enregistré",
    not_saved: "Non enregistré\u{a0}:",
    invalid_shortcut: "le raccourci n’est pas une combinaison de touches valide.",
    no_autostart_entry: "aucune entrée de démarrage automatique n’ouvre Cyrano\u{a0}: installez-le avec son paquet.",
    no_run_value: "Cyrano n’est pas parmi les applications de démarrage de Windows\u{a0}: réinstallez-le depuis cyrano.help.",
    switch_on_in_login_items: "activez Cyrano dans Réglages Système → Général → Ouverture.",
    configuration_load_problem: "Impossible de lire les réglages\u{a0}: le formulaire est donc vide\u{a0}; \
                                 en enregistrant, vous les remplacerez.",
    close: "Fermer",
    ai_provider: &ai_provider_page_text::FRENCH,
    provider_options: &provider_options_text::FRENCH,
    preferences: &preferences_page_text::FRENCH,
    memory: &memory_page_text::FRENCH,
    helpers: &helpers_page_text::FRENCH,
    permissions: &permissions_page_text::FRENCH,
    advanced: &advanced_page_text::FRENCH,
    text_field_menu: &text_field_menu_text::FRENCH,
};
