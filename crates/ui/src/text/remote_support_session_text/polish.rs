use super::RemoteSupportSessionText;

// The helper's gender is unknown, and so is the user's, and a past tense would
// show them: the sentences about them use the present, the future, a verb in
// the infinitive or a noun, as the missed call's title does.
pub(crate) const POLISH: RemoteSupportSessionText = RemoteSupportSessionText {
    remote_support: "Pomoc zdalna",
    not_connected_title: "Nie mogę się połączyć",
    not_connected_hint_template: "Sieć na to nie pozwala. {name} może zadzwonić ponownie za jakiś czas.",
    sees_screen: "Widzi twój ekran i cię słyszy",
    ended_title: "Pomoc zdalna zakończona",
    ended_hint_template: "{name} już nie widzi twojego ekranu.",
    end: "Zakończ",
    microphone_on: "Mikrofon włączony",
    microphone_off: "Mikrofon wyłączony",
    helper_call_title_template: "{name} dzwoni do ciebie",
    helper_call_hint_template: "Jeśli odbierzesz, {name} zobaczy twój ekran i porozmawiacie.",
    missed_call_title_template: "Nieodebrane połączenie: {name}",
    missed_call_hint_template: "Jeśli nadal potrzebujesz pomocy, zadzwoń przez telefon: {name}.",
    decline: "Odrzuć",
    answer: "Odbierz",
};
