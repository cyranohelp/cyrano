use super::PreferencesPageText;
use crate::text::SpecialKeyNames;

pub(crate) const SPANISH: PreferencesPageText = PreferencesPageText {
    title: "Preferencias",
    language_label: "Idioma",
    language_auto_template: "El del ordenador ({language})",
    shortcut_label: "Pedir ayuda",
    shortcut_click_to_change: "Haz clic para cambiarla",
    shortcut_press_new_key: "Pulsa la nueva tecla…",
    shortcut_fn_hint: "En un MacBook, mantén pulsada también fn.",
    shortcut_unregistered: "Cyrano no puede usar esta tecla, quizá porque la usa otro programa: elige otra.",
    bound_shortcut_note: "Se cambia en Configuración › Aplicaciones › Cyrano",
    shortcut_mode_label: "Uso de la tecla",
    push_to_talk: "Mantenla pulsada",
    press_twice: "Pulsa y vuelve a pulsar",
    read_aloud_label: "Voz",
    read_aloud_switch: "Lee los pasos en voz alta",
    sound_effects_label: "Sonidos",
    sound_effects_switch: "Reproduce efectos de sonido",
    start_at_login_label: "Inicio",
    start_at_login_switch: "Se abre al encender el ordenador",
    special_key_names: SpecialKeyNames {
        calculator: "Calculadora",
        mail: "Correo",
        computer: "Equipo",
        media: "Multimedia",
        home_page: "Página de inicio",
        search: "Buscar",
        favourites: "Favoritos",
    },
};
