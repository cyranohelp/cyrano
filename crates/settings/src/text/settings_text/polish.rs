use super::SettingsText;
use crate::text::{
    advanced_page_text, ai_provider_page_text, helpers_page_text, memory_page_text, permissions_page_text,
    preferences_page_text, provider_options_text, text_field_menu_text,
};

pub(super) const POLISH: SettingsText = SettingsText {
    window_title: "Ustawienia Cyrano",
    sidebar_version_template: "Wersja {version}",
    save: "Zapisz",
    no_changes: "Brak zmian",
    changes_to_save: "Niezapisane zmiany",
    saved: "Zapisano",
    not_saved: "Nie zapisano:",
    invalid_shortcut: "skrót nie jest prawidłową kombinacją klawiszy.",
    no_autostart_entry: "żaden wpis autostartu nie uruchamia Cyrano: zainstaluj go z jego pakietu.",
    no_run_value: "Cyrano nie ma wśród aplikacji autostartu Windows: zainstaluj go ponownie ze strony cyrano.help.",
    switch_on_in_login_items: "włącz Cyrano w Ustawieniach systemowych → Ogólne → Rzeczy otwierane podczas logowania.",
    configuration_load_problem: "Nie udało się odczytać ustawień, więc formularz jest pusty; zapisanie zastąpi \
                                 dotychczasowe ustawienia.",
    close: "Zamknij",
    ai_provider: &ai_provider_page_text::POLISH,
    provider_options: &provider_options_text::POLISH,
    preferences: &preferences_page_text::POLISH,
    memory: &memory_page_text::POLISH,
    helpers: &helpers_page_text::POLISH,
    permissions: &permissions_page_text::POLISH,
    advanced: &advanced_page_text::POLISH,
    text_field_menu: &text_field_menu_text::POLISH,
};
