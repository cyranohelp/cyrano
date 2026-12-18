use super::PreferencesPageText;
use crate::text::SpecialKeyNames;

pub(crate) const GERMAN: PreferencesPageText = PreferencesPageText {
    title: "Allgemein",
    language_label: "Sprache",
    language_auto_template: "Wie der Computer ({language})",
    shortcut_label: "Um Hilfe bitten",
    shortcut_click_to_change: "Zum Ändern klicken",
    shortcut_press_new_key: "Drücken Sie die neue Taste…",
    shortcut_fn_hint: "Halten Sie auf einem MacBook zusätzlich fn gedrückt.",
    shortcut_unregistered: "Cyrano kann diese Taste nicht nutzen, vielleicht weil ein anderes Programm sie verwendet: Wählen Sie eine andere.",
    bound_shortcut_note: "Sie können sie in Einstellungen › Anwendungen › Cyrano ändern",
    shortcut_mode_label: "Bedienung der Taste",
    push_to_talk: "Gedrückt halten",
    press_twice: "Drücken, erneut drücken",
    read_aloud_label: "Stimme",
    read_aloud_switch: "Liest die Schritte vor",
    sound_effects_label: "Töne",
    sound_effects_switch: "Spielt Klangeffekte ab",
    start_at_login_label: "Autostart",
    start_at_login_switch: "Öffnet sich beim Einschalten des Computers",
    special_key_names: SpecialKeyNames {
        calculator: "Rechner",
        mail: "E-Mail",
        computer: "Computer",
        media: "Medien",
        home_page: "Startseite",
        search: "Suchen",
        favourites: "Favoriten",
    },
};
