use super::{HelpersPageText, month_name};
use crate::helpers::key_received_date::KeyReceivedDate;

pub(crate) const LITHUANIAN: HelpersPageText = HelpersPageText {
    title: "Nuotolinė pagalba",
    introduction: "Pagalbininkas – tai žmogus, kuriuo pasitikite. Nuotolinės pagalbos sesijos metu jis mato jūsų \
                   ekraną, kalba su jumis ir rodo, kur spustelėti.",
    your_profile: "Kaip jus mato pagalbininkai",
    your_name_hint: "Koks jūsų vardas?",
    name_needed: "Pirmiausia įrašykite savo vardą ir jį išsaugokite: pagalbininkai jį mato.",
    your_profile_save_failed: "Jūsų vardo išsaugoti nepavyksta.",
    your_helpers: "Jūsų pagalbininkai",
    add_helper: "Pridėti pagalbininką",
    name_hint: "Koks jo vardas?",
    choose_photo: "Pasirinkti nuotrauką",
    change_photo: "Pakeisti nuotrauką",
    pictures: "Paveikslėliai",
    generate_pairing_code: "Sukurti kodą",
    save: "Išsaugoti",
    cancel: "Atšaukti",
    close: "Uždaryti",
    no_key_yet: "Dar neturi rakto",
    waiting: "Laukiama",
    pairing_instruction_template: "{name} atidaro {address} ir įveda šį kodą. \
                                   Kodas galioja 10 minučių ir tik vieną kartą. \
                                   Perduokite jį tik pažįstamam žmogui, kuriuo pasitikite, niekada – tam, kas jums \
                                   paskambino.",
    key_received: "Gavo raktą",
    edit_template: "Redaguoti: {name}",
    remove_template: "Pašalinti: {name}",
    photo_unreadable: "Šio paveikslėlio naudoti negalima. Pasirinkite kitą.",
    save_failed: "Pagalbininko išsaugoti nepavyksta.",
    pairing_failed: "Kodo sukurti nepavyksta. Pabandykite vėliau.",
    pairing_expired: "Kodas nebegalioja. Sukurkite naują.",
    wrong_pairing_code: "Įvestas kodas netiko arba ryšys nutrūko. Sukurkite naują.",
    remove_failed: "Pagalbininko pašalinti nepavyksta.",
    load_problem: "Pagalbininkų nepavyksta perskaityti.",
    key_since: lithuanian_key_since,
};

/// In the genitive, as a date names them.
const LITHUANIAN_MONTHS: [&str; 12] = [
    "sausio",
    "vasario",
    "kovo",
    "balandžio",
    "gegužės",
    "birželio",
    "liepos",
    "rugpjūčio",
    "rugsėjo",
    "spalio",
    "lapkričio",
    "gruodžio",
];

fn lithuanian_key_since(key_received_date: KeyReceivedDate, show_year: bool) -> String {
    let month = month_name(&LITHUANIAN_MONTHS, key_received_date);
    let year = if show_year { format!("{} m. ", key_received_date.year) } else { String::new() };
    format!("Raktą turi nuo {year}{month} {} d.", key_received_date.day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lithuanian_puts_the_year_first_when_it_shows() {
        // Exercise
        let key_since = lithuanian_key_since(KeyReceivedDate { year: 2025, month: 12, day: 8 }, true);

        // Verify
        assert_eq!(key_since, "Raktą turi nuo 2025 m. gruodžio 8 d.");
    }
}
