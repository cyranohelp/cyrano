use super::RemoteSupportSessionText;

pub(crate) const ITALIAN: RemoteSupportSessionText = RemoteSupportSessionText {
    remote_support: "Supporto remoto",
    not_connected_title: "Non riesco a collegarmi",
    not_connected_hint_template: "La rete non lo permette. {name} può richiamarti tra un po’.",
    sees_screen: "Vede il tuo schermo e ti sente",
    ended_title: "Sessione di supporto remoto finita",
    ended_hint_template: "{name} non vede più il tuo schermo.",
    end: "Termina",
    microphone_on: "Microfono acceso",
    microphone_off: "Microfono spento",
    helper_call_title_template: "{name} ti chiama",
    helper_call_hint_template: "Se rispondi, {name} vede il tuo schermo e vi parlate.",
    missed_call_title_template: "{name} ti ha cercato",
    missed_call_hint_template: "Se hai ancora bisogno di aiuto, telefona a {name}.",
    decline: "Rifiuta",
    answer: "Rispondi",
};
