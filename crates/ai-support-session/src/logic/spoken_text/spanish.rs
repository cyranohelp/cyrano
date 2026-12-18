use super::SpokenText;

pub(super) const SPANISH: SpokenText = SpokenText {
    not_heard: "No te he entendido. Probemos otra vez: habla despacio, cerca del ordenador.",
    still_looking: "Un momento, todavía estoy mirando la pantalla: espera mi respuesta.",
    cannot_help: "En esto no puedo ayudarte. Prueba a pedírmelo de otra manera.",
    done: "¡Hecho!",
    caution_warning: "Cuidado.",
    manual_step_next_hint_template: "Cuando hayas terminado, pulsa {next_button_label}.",
    click_step_next_hint_template: "Cuando hayas hecho clic, pulsa mi botón {next_button_label}.",
    one_suggested_action_template: "¿{label}?",
    two_suggested_actions_template: "¿{first}, o {second}?",
    allowance_exhausted: "Has llegado al límite de este mes. Podré ayudarte de nuevo el mes que viene.",
    desktop_app_outdated: "Esta versión de Cyrano ya no funciona. Descarga la nueva desde cyrano.help.",
    signed_out: "Tienes que volver a iniciar sesión, en los ajustes de Cyrano.",
    no_plan: "Tu cuenta no tiene ningún plan. Introduce un código de invitación en los ajustes de Cyrano.",
    conversation_expired: "Ha pasado demasiado tiempo. Vuelve a preguntarme.",
    provider_key_refused: "El proveedor de IA ha rechazado tu clave. Revísala en los ajustes de Cyrano.",
    reasoning_level_refused: "El proveedor de IA no acepta el nivel de razonamiento elegido para este modelo. Elige otro en los ajustes de Cyrano.",
    screen_not_shared: "No veo la pantalla. Para ayudarte necesito verla: vuelve a intentarlo y compártela.",
    other_screen_shared: "Veo la otra pantalla. Vuelve a intentarlo y elige la pantalla donde estoy yo.",
    other: "Algo ha fallado. Vuelve a intentarlo dentro de un momento.",
};
