use super::PreferencesPageText;
use crate::text::SpecialKeyNames;

pub(crate) const ENGLISH: PreferencesPageText = PreferencesPageText {
    title: "Preferences",
    language_label: "Language",
    language_auto_template: "The computer's ({language})",
    shortcut_label: "Ask for help",
    shortcut_click_to_change: "Click to change it",
    shortcut_press_new_key: "Press the new key…",
    shortcut_fn_hint: "On a MacBook, hold fn too.",
    shortcut_unregistered: "Cyrano can't use this key, perhaps because another program uses it: choose another.",
    bound_shortcut_note: "Change it in Settings › Apps › Cyrano",
    shortcut_mode_label: "Shortcut mode",
    push_to_talk: "Hold",
    press_twice: "Press, press again",
    read_aloud_label: "Voice",
    read_aloud_switch: "Reads the steps aloud",
    sound_effects_label: "Sounds",
    sound_effects_switch: "Plays sound effects",
    start_at_login_label: "Startup",
    start_at_login_switch: "Opens when the computer starts",
    special_key_names: SpecialKeyNames {
        calculator: "Calculator",
        mail: "Mail",
        computer: "Computer",
        media: "Media",
        home_page: "Home page",
        search: "Search",
        favourites: "Favourites",
    },
};
