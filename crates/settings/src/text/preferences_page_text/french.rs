use super::PreferencesPageText;
use crate::text::SpecialKeyNames;

pub(crate) const FRENCH: PreferencesPageText = PreferencesPageText {
    title: "Préférences",
    language_label: "Langue",
    language_auto_template: "Celle de l’ordinateur ({language})",
    shortcut_label: "Demander de l’aide",
    shortcut_click_to_change: "Cliquez pour modifier",
    shortcut_press_new_key: "Appuyez sur la nouvelle touche…",
    shortcut_fn_hint: "Sur un MacBook, maintenez aussi la touche fn.",
    shortcut_unregistered: "Cyrano ne peut pas utiliser cette touche, peut-être parce qu’un autre programme \
                            l’utilise\u{a0}: choisissez-en une autre.",
    bound_shortcut_note: "Modifiez-la dans Paramètres › Applications › Cyrano",
    shortcut_mode_label: "Utilisation de la touche",
    push_to_talk: "Maintenir enfoncée",
    press_twice: "Appuyer, puis réappuyer",
    read_aloud_label: "Voix",
    read_aloud_switch: "Lit les étapes à voix haute",
    sound_effects_label: "Sons",
    sound_effects_switch: "Joue des effets sonores",
    start_at_login_label: "Démarrage",
    start_at_login_switch: "S’ouvre au démarrage de l’ordinateur",
    update_installation_label: "Mises à jour",
    automatic_updates: "Automatiques",
    updates_asked_first: "Demande avant",
    special_key_names: SpecialKeyNames {
        calculator: "Calculatrice",
        mail: "Courrier",
        computer: "Ordinateur",
        media: "Multimédia",
        home_page: "Page d’accueil",
        search: "Rechercher",
        favourites: "Favoris",
    },
    shortcut_laptop_fn_hint: "Sur certains ordinateurs portables, maintenez aussi la touche Fn.",
};
