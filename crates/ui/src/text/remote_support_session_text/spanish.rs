use super::RemoteSupportSessionText;

// Spanish would agree an adjective with the helper's gender, which the name
// does not tell: the templates avoid adjectives about `{name}`.
pub(crate) const SPANISH: RemoteSupportSessionText = RemoteSupportSessionText {
    remote_support: "Asistencia remota",
    not_connected_title: "No consigo conectarme",
    not_connected_hint_template: "La red no lo permite. {name} podrá volver a llamarte dentro de un rato.",
    sees_screen: "Ve tu pantalla y te oye",
    ended_title: "Asistencia remota terminada",
    ended_hint_template: "{name} ya no ve tu pantalla.",
    end: "Terminar",
    microphone_on: "Micrófono encendido",
    microphone_off: "Micrófono apagado",
    helper_call_title_template: "{name} te llama",
    helper_call_hint_template: "Si respondes, {name} verá tu pantalla y podréis hablar.",
    missed_call_title_template: "{name} ha intentado llamarte",
    missed_call_hint_template: "Si todavía necesitas ayuda, llama por teléfono a {name}.",
    decline: "Rechazar",
    answer: "Responder",
};
