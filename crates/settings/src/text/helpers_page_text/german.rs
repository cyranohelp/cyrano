use super::{HelpersPageText, month_name};
use crate::helpers::key_received_date::KeyReceivedDate;

pub(crate) const GERMAN: HelpersPageText = HelpersPageText {
    title: "Fernhilfe",
    introduction: "Ein Helfer ist eine Person, der Sie vertrauen. Bei der Fernhilfe sieht Ihr Helfer Ihren Bildschirm, \
                   spricht mit Ihnen und zeigt Ihnen, wo Sie klicken müssen.",
    your_profile: "So sehen Ihre Helfer Sie",
    your_name_hint: "Wie heißen Sie?",
    name_needed: "Geben Sie zuerst Ihren Namen ein und speichern Sie ihn: Ihre Helfer sehen ihn.",
    your_profile_save_failed: "Ihr Name kann nicht gespeichert werden.",
    your_helpers: "Ihre Helfer",
    add_helper: "Helfer hinzufügen",
    name_hint: "Wie heißt die Person?",
    choose_photo: "Foto auswählen",
    change_photo: "Foto ändern",
    pictures: "Bilder",
    generate_pairing_code: "Code erstellen",
    save: "Speichern",
    cancel: "Abbrechen",
    close: "Schließen",
    no_key_yet: "Hat noch keinen Schlüssel",
    waiting: "Ausstehend",
    pairing_instruction_template: "{name} öffnet {address} und gibt diesen Code ein. \
                                   Er gilt 10 Minuten und funktioniert nur einmal. \
                                   Geben Sie ihn nur einer Person, die Sie kennen und der Sie vertrauen, nie \
                                   jemandem, der Sie angerufen hat.",
    key_received: "Hat den Schlüssel erhalten",
    edit_template: "{name} bearbeiten",
    remove_template: "{name} entfernen",
    photo_unreadable: "Dieses Bild lässt sich nicht verwenden. Wählen Sie ein anderes.",
    save_failed: "Der Helfer kann nicht gespeichert werden.",
    pairing_failed: "Ich kann den Code nicht erstellen. Versuchen Sie es etwas später noch einmal.",
    pairing_expired: "Der Code gilt nicht mehr. Erstellen Sie einen neuen.",
    wrong_pairing_code: "Der eingegebene Code stimmte nicht, oder die Verbindung wurde unterbrochen. Erstellen Sie \
                         einen neuen.",
    remove_failed: "Der Helfer kann nicht entfernt werden.",
    load_problem: "Die Helfer können nicht geladen werden.",
    key_since: german_key_since,
};

const GERMAN_MONTHS: [&str; 12] = [
    "Januar",
    "Februar",
    "März",
    "April",
    "Mai",
    "Juni",
    "Juli",
    "August",
    "September",
    "Oktober",
    "November",
    "Dezember",
];

/// "Hat den Schlüssel seit dem 8. Dezember": "seit dem" takes the dative, in
/// which month names do not change, and the day is an ordinal, written with a
/// full stop after its number.
fn german_key_since(key_received_date: KeyReceivedDate, show_year: bool) -> String {
    let month = month_name(&GERMAN_MONTHS, key_received_date);
    let year = if show_year { format!(" {}", key_received_date.year) } else { String::new() };
    format!("Hat den Schlüssel seit dem {}. {month}{year}", key_received_date.day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn german_writes_the_day_as_an_ordinal_with_a_full_stop() {
        // Exercise
        let key_since = german_key_since(KeyReceivedDate { year: 2025, month: 12, day: 8 }, false);

        // Verify
        assert_eq!(key_since, "Hat den Schlüssel seit dem 8. Dezember");
    }
}
