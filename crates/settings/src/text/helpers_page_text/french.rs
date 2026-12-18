use super::{HelpersPageText, month_name};
use crate::helpers::key_received_date::KeyReceivedDate;

// The templates put `{name}` only where nothing elides before it, as "de"
// would before a vowel, and avoid the words that would agree with the helper's
// gender.
pub(crate) const FRENCH: HelpersPageText = HelpersPageText {
    title: "Assistance à distance",
    introduction: "Un aidant est une personne de confiance. Pendant une session d’assistance à distance, il voit \
                   votre écran, vous parle et vous montre où cliquer.",
    your_profile: "Comment vos aidants vous voient",
    your_name_hint: "Comment vous appelez-vous\u{a0}?",
    name_needed: "Écrivez d’abord votre nom et enregistrez-le\u{a0}: vos aidants le voient.",
    your_profile_save_failed: "Impossible d’enregistrer votre nom.",
    your_helpers: "Vos aidants",
    add_helper: "Ajouter un aidant",
    name_hint: "Quel est son nom\u{a0}?",
    choose_photo: "Choisir une photo",
    change_photo: "Changer la photo",
    pictures: "Images",
    generate_pairing_code: "Générer un code",
    save: "Enregistrer",
    cancel: "Annuler",
    close: "Fermer",
    no_key_yet: "N’a pas encore la clé",
    waiting: "En attente",
    pairing_instruction_template: "{name} ouvre {address} et saisit ce code. \
                                   Il est valable 10 minutes, une seule fois. \
                                   Ne le donnez qu’à une personne que vous connaissez et en qui vous avez confiance, \
                                   jamais à quelqu’un qui vous a téléphoné.",
    key_received: "A reçu la clé",
    edit_template: "Modifier {name}",
    remove_template: "Retirer {name}",
    photo_unreadable: "Impossible d’utiliser cette image. Choisissez-en une autre.",
    save_failed: "Impossible d’enregistrer l’aidant.",
    pairing_failed: "Impossible de générer le code. Réessayez un peu plus tard.",
    pairing_expired: "Le code n’est plus valable. Générez-en un nouveau.",
    wrong_pairing_code: "Le code saisi ne correspondait pas, ou la connexion a été interrompue. Générez-en un nouveau.",
    remove_failed: "Impossible de retirer l’aidant.",
    load_problem: "Impossible de lire la liste des aidants.",
    key_since: french_key_since,
};

/// In lower case, as French writes them within a date.
const FRENCH_MONTHS: [&str; 12] = [
    "janvier",
    "février",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "août",
    "septembre",
    "octobre",
    "novembre",
    "décembre",
];

/// "A sa clé depuis le 8 décembre": French writes the first of the month as an
/// ordinal, "1er", and the other days as cardinals. Unlike Italian, "le" never
/// elides before a day, not even before "8" and "11".
fn french_key_since(key_received_date: KeyReceivedDate, show_year: bool) -> String {
    let day = match key_received_date.day {
        1 => "1er".to_string(),
        day => day.to_string(),
    };
    let month = month_name(&FRENCH_MONTHS, key_received_date);
    let year = if show_year { format!(" {}", key_received_date.year) } else { String::new() };
    format!("A sa clé depuis le {day} {month}{year}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn french_writes_the_first_of_the_month_as_an_ordinal() {
        // Exercise
        let key_since = french_key_since(KeyReceivedDate { year: 2025, month: 12, day: 1 }, false);

        // Verify
        assert_eq!(key_since, "A sa clé depuis le 1er décembre");
    }

    #[test]
    fn french_keeps_the_article_whole_before_the_eighth() {
        // Exercise
        let key_since = french_key_since(KeyReceivedDate { year: 2025, month: 12, day: 8 }, false);

        // Verify
        assert_eq!(key_since, "A sa clé depuis le 8 décembre");
    }
}
