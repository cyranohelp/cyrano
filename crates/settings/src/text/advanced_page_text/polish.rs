use super::AdvancedPageText;

pub(crate) const POLISH: AdvancedPageText = AdvancedPageText {
    title: "Zaawansowane",
    additional_instructions_label: "Dodatkowe instrukcje",
    additional_instructions_note: "Cyrano czyta te instrukcje przy każdej prośbie. Napisz na przykład, jaką masz \
                                   drukarkę, jakich programów używasz albo jak ma cię prowadzić.",
    additional_instructions_load_problem: "Nie udało się odczytać dodatkowych instrukcji, więc nie można ich tutaj \
                                           edytować.",
    additional_instructions_location_problem: "Nie udało się odczytać ustawień, więc nie wiadomo, gdzie są \
                                               dodatkowe instrukcje, i nie można ich tutaj edytować.",
    guidance_instructions_label: "Instrukcje",
    guidance_instructions_note: "To, co model otrzymuje z każdą prośbą. Słowa w nawiasach klamrowych są uzupełniane na początku każdej rozmowy.",
    guidance_instructions_load_problem: "Nie udało się odczytać instrukcji, więc nie można ich tutaj edytować.",
    restore_default: "Przywróć domyślne",
};
