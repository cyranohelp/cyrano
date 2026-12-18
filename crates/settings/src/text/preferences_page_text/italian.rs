use super::PreferencesPageText;
use crate::text::SpecialKeyNames;

pub(crate) const ITALIAN: PreferencesPageText = PreferencesPageText {
    title: "Preferenze",
    language_label: "Lingua",
    language_auto_template: "Quella del computer ({language})",
    shortcut_label: "Chiedi aiuto",
    shortcut_click_to_change: "Fai clic per cambiarlo",
    shortcut_press_new_key: "Premi il nuovo tasto…",
    shortcut_fn_hint: "Su un MacBook, tieni premuto anche fn.",
    shortcut_unregistered: "Cyrano non riesce a usare questo tasto, forse perché lo usa un altro programma: scegline un altro.",
    bound_shortcut_note: "Si cambia in Impostazioni › Applicazioni › Cyrano",
    shortcut_mode_label: "Uso del tasto",
    push_to_talk: "Tieni premuto",
    press_twice: "Premi e ripremi",
    read_aloud_label: "Voce",
    read_aloud_switch: "Legge ad alta voce i passi",
    sound_effects_label: "Suoni",
    sound_effects_switch: "Riproduce effetti sonori",
    start_at_login_label: "Avvio",
    start_at_login_switch: "Si apre all’accensione del computer",
    special_key_names: SpecialKeyNames {
        calculator: "Calcolatrice",
        mail: "Posta",
        computer: "Computer",
        media: "Multimedia",
        home_page: "Pagina iniziale",
        search: "Cerca",
        favourites: "Preferiti",
    },
};
