use super::{HelpersPageText, month_name};
use crate::helpers::key_received_date::KeyReceivedDate;

pub(crate) const ITALIAN: HelpersPageText = HelpersPageText {
    title: "Supporto remoto",
    introduction: "Un aiutante è una persona di cui ti fidi. In una sessione di supporto remoto vede il tuo schermo, \
                   ti parla e ti indica dove fare clic.",
    your_profile: "Come ti vedono i tuoi aiutanti",
    your_name_hint: "Come ti chiami?",
    name_needed: "Prima scrivi il tuo nome e salvalo: i tuoi aiutanti lo vedono.",
    your_profile_save_failed: "Non riesco a salvare il tuo nome.",
    your_helpers: "I tuoi aiutanti",
    add_helper: "Aggiungi un aiutante",
    name_hint: "Come si chiama?",
    choose_photo: "Scegli una foto",
    change_photo: "Cambia la foto",
    pictures: "Immagini",
    generate_pairing_code: "Genera codice",
    save: "Salva",
    cancel: "Annulla",
    close: "Chiudi",
    no_key_yet: "Non ha ancora la chiave",
    waiting: "In attesa",
    pairing_instruction_template: "{name} apre {address} e scrive questo codice. \
                                   Vale 10 minuti e funziona una volta sola. \
                                   Dallo solo a una persona che conosci e di cui ti fidi, mai a qualcuno che ti ha \
                                   telefonato.",
    key_received: "Ha ricevuto la chiave",
    edit_template: "Modifica {name}",
    remove_template: "Rimuovi {name}",
    photo_unreadable: "Questa immagine non si può usare. Scegline un’altra.",
    save_failed: "Non riesco a salvare l’aiutante.",
    pairing_failed: "Non riesco a generare il codice. Riprova tra un po’.",
    pairing_expired: "Il codice non vale più. Generane uno nuovo.",
    wrong_pairing_code: "Il codice scritto non corrispondeva, o la connessione si è interrotta. Generane uno nuovo.",
    remove_failed: "Non riesco a rimuovere l’aiutante.",
    load_problem: "Non riesco a leggere gli aiutanti.",
    key_since: italian_key_since,
};

const ITALIAN_MONTHS: [&str; 12] = [
    "gennaio",
    "febbraio",
    "marzo",
    "aprile",
    "maggio",
    "giugno",
    "luglio",
    "agosto",
    "settembre",
    "ottobre",
    "novembre",
    "dicembre",
];

/// "Ha la chiave dall’8 dicembre": "dal" elides before the days said with a
/// vowel, the 1st, the 8th and the 11th.
fn italian_key_since(key_received_date: KeyReceivedDate, show_year: bool) -> String {
    let preposition = match key_received_date.day {
        1 | 8 | 11 => "Ha la chiave dall’",
        _ => "Ha la chiave dal ",
    };
    let month = month_name(&ITALIAN_MONTHS, key_received_date);
    let year = if show_year { format!(" {}", key_received_date.year) } else { String::new() };
    format!("{preposition}{} {month}{year}", key_received_date.day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn italian_elides_the_preposition_before_the_eighth() {
        // Exercise
        let key_since = italian_key_since(KeyReceivedDate { year: 2025, month: 12, day: 8 }, false);

        // Verify
        assert_eq!(key_since, "Ha la chiave dall’8 dicembre");
    }

    #[test]
    fn italian_keeps_the_preposition_before_the_second() {
        // Exercise
        let key_since = italian_key_since(KeyReceivedDate { year: 2025, month: 12, day: 2 }, false);

        // Verify
        assert_eq!(key_since, "Ha la chiave dal 2 dicembre");
    }
}
