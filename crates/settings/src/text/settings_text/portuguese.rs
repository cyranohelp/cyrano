use super::SettingsText;
use crate::text::{
    advanced_page_text, ai_provider_page_text, helpers_page_text, memory_page_text, permissions_page_text,
    preferences_page_text, provider_options_text, text_field_menu_text,
};

pub(super) const PORTUGUESE: SettingsText = SettingsText {
    window_title: "Definições do Cyrano",
    sidebar_version_template: "Versão {version}",
    save: "Guardar",
    no_changes: "Sem alterações",
    changes_to_save: "Alterações por guardar",
    saved: "Guardado",
    not_saved: "Não guardado:",
    invalid_shortcut: "o atalho não é uma combinação de teclas válida.",
    no_autostart_entry: "nenhuma entrada de arranque automático abre o Cyrano: instale-o com o respetivo pacote.",
    no_run_value: "o Cyrano não está entre as aplicações de arranque do Windows: reinstale-o a partir de cyrano.help.",
    switch_on_in_login_items: "ative o Cyrano em Definições do Sistema → Geral → Elementos de início de sessão.",
    configuration_load_problem: "Não foi possível ler as definições, por isso o formulário começa vazio; ao \
                                 guardar, serão substituídas.",
    close: "Fechar",
    ai_provider: &ai_provider_page_text::PORTUGUESE,
    provider_options: &provider_options_text::PORTUGUESE,
    preferences: &preferences_page_text::PORTUGUESE,
    memory: &memory_page_text::PORTUGUESE,
    helpers: &helpers_page_text::PORTUGUESE,
    permissions: &permissions_page_text::PORTUGUESE,
    advanced: &advanced_page_text::PORTUGUESE,
    text_field_menu: &text_field_menu_text::PORTUGUESE,
};
