use super::RemoteSupportSessionText;

// German repeats `{name}` where English has "they": its pronouns would need
// the helper's gender.
pub(crate) const GERMAN: RemoteSupportSessionText = RemoteSupportSessionText {
    remote_support: "Fernhilfe",
    not_connected_title: "Keine Verbindung möglich",
    not_connected_hint_template: "Das Netzwerk lässt es nicht zu. {name} kann Sie etwas später noch einmal anrufen.",
    sees_screen: "Sieht Ihren Bildschirm und hört Sie",
    ended_title: "Fernhilfe beendet",
    ended_hint_template: "{name} sieht Ihren Bildschirm nicht mehr.",
    end: "Beenden",
    microphone_on: "Mikrofon an",
    microphone_off: "Mikrofon aus",
    helper_call_title_template: "{name} ruft Sie an",
    helper_call_hint_template: "Wenn Sie annehmen, sieht {name} Ihren Bildschirm, und Sie können miteinander sprechen.",
    missed_call_title_template: "{name} hat versucht, Sie zu erreichen",
    missed_call_hint_template: "Wenn Sie noch Hilfe brauchen, rufen Sie {name} telefonisch an.",
    decline: "Ablehnen",
    answer: "Annehmen",
};
