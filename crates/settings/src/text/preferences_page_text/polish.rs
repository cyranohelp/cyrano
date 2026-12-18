use super::PreferencesPageText;
use crate::text::SpecialKeyNames;

pub(crate) const POLISH: PreferencesPageText = PreferencesPageText {
    title: "Preferencje",
    language_label: "Język",
    language_auto_template: "Język komputera ({language})",
    shortcut_label: "Poproś o pomoc",
    shortcut_click_to_change: "Kliknij, aby zmienić",
    shortcut_press_new_key: "Naciśnij nowy klawisz…",
    shortcut_fn_hint: "Na MacBooku przytrzymaj też fn.",
    shortcut_unregistered: "Cyrano nie może użyć tego klawisza, być może korzysta z niego inny program: wybierz inny.",
    bound_shortcut_note: "Zmienia się go w Ustawienia › Programy › Cyrano",
    shortcut_mode_label: "Użycie klawisza",
    push_to_talk: "Przytrzymaj",
    press_twice: "Naciśnij, potem znowu",
    read_aloud_label: "Głos",
    read_aloud_switch: "Czyta kroki na głos",
    sound_effects_label: "Dźwięki",
    sound_effects_switch: "Odtwarza efekty dźwiękowe",
    start_at_login_label: "Uruchamianie",
    start_at_login_switch: "Otwiera się po włączeniu komputera",
    special_key_names: SpecialKeyNames {
        calculator: "Kalkulator",
        mail: "Poczta",
        computer: "Komputer",
        media: "Multimedia",
        home_page: "Strona główna",
        search: "Szukaj",
        favourites: "Ulubione",
    },
};
