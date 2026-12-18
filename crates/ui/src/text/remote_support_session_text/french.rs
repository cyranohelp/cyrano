use super::RemoteSupportSessionText;

// French elides "de" and "que" before a vowel, which a name may start with: the
// templates put `{name}` only where nothing elides before it. They also avoid
// the participles and adjectives that would agree with the helper's gender.
pub(crate) const FRENCH: RemoteSupportSessionText = RemoteSupportSessionText {
    remote_support: "Assistance à distance",
    not_connected_title: "Je n’arrive pas à me connecter",
    not_connected_hint_template: "Le réseau ne le permet pas. {name} pourra vous rappeler un peu plus tard.",
    sees_screen: "Voit votre écran et vous entend",
    ended_title: "Assistance à distance terminée",
    ended_hint_template: "{name} ne voit plus votre écran.",
    end: "Terminer",
    microphone_on: "Micro activé",
    microphone_off: "Micro coupé",
    helper_call_title_template: "{name} vous appelle",
    helper_call_hint_template: "Si vous répondez, {name} verra votre écran et vous pourrez vous parler.",
    missed_call_title_template: "{name} a essayé de vous joindre",
    missed_call_hint_template: "Si vous avez encore besoin d’aide, téléphonez à {name}.",
    decline: "Refuser",
    answer: "Répondre",
};
