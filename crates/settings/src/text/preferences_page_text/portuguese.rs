use super::PreferencesPageText;
use crate::text::SpecialKeyNames;

pub(crate) const PORTUGUESE: PreferencesPageText = PreferencesPageText {
    title: "Preferências",
    language_label: "Idioma",
    language_auto_template: "O do computador ({language})",
    shortcut_label: "Pedir ajuda",
    shortcut_click_to_change: "Clique para alterar",
    shortcut_press_new_key: "Prima a nova tecla…",
    shortcut_fn_hint: "Num MacBook, mantenha também premida a tecla fn.",
    shortcut_unregistered: "O Cyrano não consegue usar esta tecla, talvez porque outro programa a esteja a usar: escolha outra.",
    bound_shortcut_note: "Muda-se em Definições › Aplicações › Cyrano",
    shortcut_mode_label: "Uso da tecla",
    push_to_talk: "Manter premida",
    press_twice: "Premir e voltar a premir",
    read_aloud_label: "Voz",
    read_aloud_switch: "Lê os passos em voz alta",
    sound_effects_label: "Sons",
    sound_effects_switch: "Reproduz efeitos sonoros",
    start_at_login_label: "Arranque",
    start_at_login_switch: "Abre ao ligar o computador",
    special_key_names: SpecialKeyNames {
        calculator: "Calculadora",
        mail: "Correio",
        computer: "Computador",
        media: "Multimédia",
        home_page: "Página inicial",
        search: "Pesquisar",
        favourites: "Favoritos",
    },
};
