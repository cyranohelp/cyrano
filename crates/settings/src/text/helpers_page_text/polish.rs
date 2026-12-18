use super::{HelpersPageText, month_name};
use crate::helpers::key_received_date::KeyReceivedDate;

// The helper's gender is unknown, and a past tense would show it: the
// sentences about them use the present.
pub(crate) const POLISH: HelpersPageText = HelpersPageText {
    title: "Pomoc zdalna",
    introduction: "Pomocnik to ktoś, komu ufasz. Podczas sesji pomocy zdalnej widzi twój ekran, rozmawia z tobą i \
                   pokazuje, gdzie kliknąć.",
    your_profile: "Jak widzą cię pomocnicy",
    your_name_hint: "Jak masz na imię?",
    name_needed: "Najpierw wpisz swoje imię i zapisz je: pomocnicy je widzą.",
    your_profile_save_failed: "Nie można zapisać twojego imienia.",
    your_helpers: "Twoi pomocnicy",
    add_helper: "Dodaj pomocnika",
    name_hint: "Jak ma na imię?",
    choose_photo: "Wybierz zdjęcie",
    change_photo: "Zmień zdjęcie",
    pictures: "Obrazy",
    generate_pairing_code: "Utwórz kod",
    save: "Zapisz",
    cancel: "Anuluj",
    close: "Zamknij",
    no_key_yet: "Nie ma jeszcze klucza",
    waiting: "Oczekiwanie",
    pairing_instruction_template: "{name} otwiera {address} i wpisuje ten kod. \
                                   Kod jest ważny 10 minut i działa tylko raz. \
                                   Podaj go tylko osobie, którą znasz i której ufasz, nigdy komuś, kto do ciebie \
                                   zadzwonił.",
    key_received: "Ma już klucz",
    edit_template: "Edytuj: {name}",
    remove_template: "Usuń: {name}",
    photo_unreadable: "Nie można użyć tego obrazu. Wybierz inny.",
    save_failed: "Nie można zapisać pomocnika.",
    pairing_failed: "Nie mogę utworzyć kodu. Spróbuj ponownie za chwilę.",
    pairing_expired: "Kod jest już nieważny. Utwórz nowy.",
    wrong_pairing_code: "Wpisany kod się nie zgadzał albo połączenie zostało przerwane. Utwórz nowy.",
    remove_failed: "Nie można usunąć pomocnika.",
    load_problem: "Nie można odczytać listy pomocników.",
    key_since: polish_key_since,
};

/// In the genitive, as a date names them.
const POLISH_MONTHS: [&str; 12] = [
    "stycznia",
    "lutego",
    "marca",
    "kwietnia",
    "maja",
    "czerwca",
    "lipca",
    "sierpnia",
    "września",
    "października",
    "listopada",
    "grudnia",
];

fn polish_key_since(key_received_date: KeyReceivedDate, show_year: bool) -> String {
    let month = month_name(&POLISH_MONTHS, key_received_date);
    let year = if show_year { format!(" {} r.", key_received_date.year) } else { String::new() };
    format!("Ma klucz od {} {month}{year}", key_received_date.day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn polish_names_the_month_in_the_genitive() {
        // Exercise
        let key_since = polish_key_since(KeyReceivedDate { year: 2025, month: 3, day: 8 }, false);

        // Verify
        assert_eq!(key_since, "Ma klucz od 8 marca");
    }

    #[test]
    fn polish_puts_the_year_after_the_month_when_it_shows() {
        // Exercise
        let key_since = polish_key_since(KeyReceivedDate { year: 2025, month: 12, day: 8 }, true);

        // Verify
        assert_eq!(key_since, "Ma klucz od 8 grudnia 2025 r.");
    }
}
