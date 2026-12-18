use super::SpokenText;

pub(super) const ITALIAN: SpokenText = SpokenText {
    not_heard: "Non ho capito. Riproviamo: parla con calma, vicino al computer.",
    still_looking: "Un momento, sto ancora guardando lo schermo: aspetta la mia risposta.",
    cannot_help: "Qui non riesco ad aiutarti. Prova a chiedermelo in un altro modo.",
    done: "Fatto!",
    caution_warning: "Attenzione.",
    manual_step_next_hint_template: "Quando hai fatto, premi {next_button_label}.",
    click_step_next_hint_template: "Quando hai fatto clic, premi il mio pulsante {next_button_label}.",
    one_suggested_action_template: "{label}?",
    two_suggested_actions_template: "{first}, o {second}?",
    allowance_exhausted: "Il consumo di questo mese è esaurito. Torno ad aiutarti il mese prossimo.",
    desktop_app_outdated: "Questa versione di Cyrano non funziona più. Scarica quella nuova da cyrano.help.",
    signed_out: "Devi accedere di nuovo, nelle impostazioni di Cyrano.",
    no_plan: "Il tuo account non ha un piano. Inserisci un codice d'invito nelle impostazioni di Cyrano.",
    conversation_expired: "È passato troppo tempo. Chiedimi di nuovo.",
    provider_key_refused: "Il provider AI ha rifiutato la tua chiave. Controllala nelle impostazioni di Cyrano.",
    reasoning_level_refused: "Il provider AI non accetta il livello di ragionamento scelto per questo modello. Scegline un altro nelle impostazioni di Cyrano.",
    screen_not_shared: "Non vedo lo schermo. Per aiutarti devo vederlo: riprova e condividilo.",
    other_screen_shared: "Vedo l'altro schermo. Riprova e scegli lo schermo dove sono io.",
    other: "C'è stato un problema. Riprova tra poco.",
};
