use super::SettingsText;
use crate::text::{
    advanced_page_text, ai_provider_page_text, helpers_page_text, memory_page_text, permissions_page_text,
    preferences_page_text, provider_options_text, text_field_menu_text,
};

pub(super) const LITHUANIAN: SettingsText = SettingsText {
    window_title: "Cyrano nustatymai",
    sidebar_version_template: "Versija {version}",
    save: "Išsaugoti",
    no_changes: "Pakeitimų nėra",
    changes_to_save: "Yra neišsaugotų pakeitimų",
    saved: "Išsaugota",
    not_saved: "Neišsaugota:",
    invalid_shortcut: "spartusis klavišas nėra tinkamas klavišų derinys.",
    no_autostart_entry: "nėra automatinio paleidimo įrašo, kuris paleistų Cyrano: įdiekite jį su jo paketu.",
    no_run_value: "Cyrano nėra tarp Windows paleisties programėlių: iš naujo įdiekite jį iš cyrano.help.",
    switch_on_in_login_items: "įjunkite Cyrano programoje „System Settings“ → „General“ → „Login Items“.",
    configuration_load_problem: "Nustatymų nepavyko perskaityti, todėl forma tuščia; išsaugojus jie bus pakeisti.",
    close: "Uždaryti",
    ai_provider: &ai_provider_page_text::LITHUANIAN,
    provider_options: &provider_options_text::LITHUANIAN,
    preferences: &preferences_page_text::LITHUANIAN,
    memory: &memory_page_text::LITHUANIAN,
    helpers: &helpers_page_text::LITHUANIAN,
    permissions: &permissions_page_text::LITHUANIAN,
    advanced: &advanced_page_text::LITHUANIAN,
    text_field_menu: &text_field_menu_text::LITHUANIAN,
};
