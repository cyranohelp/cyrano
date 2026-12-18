use super::RemoteSupportSessionText;

pub(crate) const LITHUANIAN: RemoteSupportSessionText = RemoteSupportSessionText {
    remote_support: "Nuotolinė pagalba",
    not_connected_title: "Nepavyksta prisijungti",
    not_connected_hint_template: "Tinklas to neleidžia. {name} galės jums perskambinti vėliau.",
    sees_screen: "Mato jūsų ekraną ir girdi jus",
    ended_title: "Nuotolinės pagalbos sesija baigta",
    ended_hint_template: "{name} nebemato jūsų ekrano.",
    end: "Baigti",
    microphone_on: "Mikrofonas įjungtas",
    microphone_off: "Mikrofonas išjungtas",
    helper_call_title_template: "{name} jums skambina",
    helper_call_hint_template: "Jei atsiliepsite, {name} matys jūsų ekraną ir galėsite kalbėtis.",
    missed_call_title_template: "{name} bandė su jumis susisiekti",
    missed_call_hint_template: "Jei vis dar reikia pagalbos, paskambinkite telefonu: {name}.",
    decline: "Atmesti",
    answer: "Atsiliepti",
};
