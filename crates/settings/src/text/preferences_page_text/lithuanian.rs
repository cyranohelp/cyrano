use super::PreferencesPageText;
use crate::text::SpecialKeyNames;

pub(crate) const LITHUANIAN: PreferencesPageText = PreferencesPageText {
    title: "Nuostatos",
    language_label: "Kalba",
    language_auto_template: "Kompiuterio ({language})",
    shortcut_label: "Prašyti pagalbos",
    shortcut_click_to_change: "Spustelėkite, kad pakeistumėte",
    shortcut_press_new_key: "Paspauskite naują klavišą…",
    shortcut_fn_hint: "„MacBook“ kompiuteryje kartu laikykite ir fn.",
    shortcut_unregistered: "Cyrano negali naudoti šio klavišo, galbūt jį naudoja kita programa: pasirinkite kitą.",
    bound_shortcut_note: "Jį pakeisite: Nustatymai › Programos › Cyrano",
    shortcut_mode_label: "Klavišo režimas",
    push_to_talk: "Laikykite nuspaudę",
    press_twice: "Paspauskite, po to vėl",
    read_aloud_label: "Balsas",
    read_aloud_switch: "Garsiai skaito žingsnius",
    sound_effects_label: "Garsai",
    sound_effects_switch: "Groja garso efektus",
    start_at_login_label: "Paleidimas",
    start_at_login_switch: "Atsidaro įjungus kompiuterį",
    special_key_names: SpecialKeyNames {
        calculator: "Skaičiuotuvas",
        mail: "Paštas",
        computer: "Kompiuteris",
        media: "Medija",
        home_page: "Pradžios puslapis",
        search: "Paieška",
        favourites: "Mėgstami",
    },
};
