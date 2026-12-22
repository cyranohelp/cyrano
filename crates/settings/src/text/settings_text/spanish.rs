use super::SettingsText;
use crate::text::{
    advanced_page_text, ai_provider_page_text, helpers_page_text, memory_page_text, permissions_page_text,
    preferences_page_text, provider_options_text, text_field_menu_text,
};

pub(super) const SPANISH: SettingsText = SettingsText {
    window_title: "Ajustes de Cyrano",
    sidebar_version_template: "Versión {version}",
    save: "Guardar",
    no_changes: "Sin cambios",
    changes_to_save: "Cambios sin guardar",
    saved: "Guardado",
    not_saved: "No guardado:",
    invalid_shortcut: "la combinación de teclas no es válida.",
    no_autostart_entry: "ninguna entrada de inicio automático abre Cyrano: instálalo con su paquete.",
    no_run_value: "Cyrano no está entre las aplicaciones de inicio de Windows: reinstálalo desde cyrano.help.",
    switch_on_in_login_items: "activa Cyrano en Ajustes del Sistema → General → Ítems de inicio.",
    configuration_load_problem: "No se han podido leer los ajustes, así que el formulario empieza vacío; al \
                                 guardar, se sustituirán.",
    close: "Cerrar",
    ai_provider: &ai_provider_page_text::SPANISH,
    provider_options: &provider_options_text::SPANISH,
    preferences: &preferences_page_text::SPANISH,
    memory: &memory_page_text::SPANISH,
    helpers: &helpers_page_text::SPANISH,
    permissions: &permissions_page_text::SPANISH,
    advanced: &advanced_page_text::SPANISH,
    text_field_menu: &text_field_menu_text::SPANISH,
};
