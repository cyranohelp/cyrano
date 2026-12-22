use super::SettingsText;
use crate::text::{
    advanced_page_text, ai_provider_page_text, helpers_page_text, memory_page_text, permissions_page_text,
    preferences_page_text, provider_options_text, text_field_menu_text,
};

pub(super) const ITALIAN: SettingsText = SettingsText {
    window_title: "Impostazioni di Cyrano",
    sidebar_version_template: "Versione {version}",
    save: "Salva",
    no_changes: "Nessuna modifica",
    changes_to_save: "Modifiche da salvare",
    saved: "Salvato",
    not_saved: "Non salvato:",
    invalid_shortcut: "il tasto non è una combinazione valida.",
    no_autostart_entry: "nessuna voce di avvio automatico apre Cyrano: installalo con il suo pacchetto.",
    no_run_value: "Cyrano non è tra le app di avvio di Windows: reinstallalo da cyrano.help.",
    switch_on_in_login_items: "accendi Cyrano in Impostazioni di Sistema → Generali → Elementi login.",
    configuration_load_problem: "Non riesco a leggere le impostazioni, quindi il modulo parte vuoto; salvare le \
                                 sostituisce.",
    close: "Chiudi",
    ai_provider: &ai_provider_page_text::ITALIAN,
    provider_options: &provider_options_text::ITALIAN,
    preferences: &preferences_page_text::ITALIAN,
    memory: &memory_page_text::ITALIAN,
    helpers: &helpers_page_text::ITALIAN,
    permissions: &permissions_page_text::ITALIAN,
    advanced: &advanced_page_text::ITALIAN,
    text_field_menu: &text_field_menu_text::ITALIAN,
};
