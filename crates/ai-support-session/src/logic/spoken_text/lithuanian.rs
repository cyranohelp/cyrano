use super::SpokenText;

pub(super) const LITHUANIAN: SpokenText = SpokenText {
    not_heard: "Nesupratau. Pabandykime dar kartą: kalbėkite ramiai, arčiau kompiuterio.",
    still_looking: "Akimirką, dar žiūriu į ekraną: palaukite mano atsakymo.",
    cannot_help: "Čia negaliu jums padėti. Pabandykite paklausti kitaip.",
    done: "Padaryta!",
    caution_warning: "Atsargiai.",
    manual_step_next_hint_template: "Kai baigsite, paspauskite „{next_button_label}“.",
    click_step_next_hint_template: "Kai spustelėsite, paspauskite mano mygtuką „{next_button_label}“.",
    one_suggested_action_template: "{label}?",
    two_suggested_actions_template: "{first}, ar {second}?",
    allowance_exhausted: "Šio mėnesio limitas išnaudotas. Vėl galėsiu jums padėti kitą mėnesį.",
    desktop_app_outdated: "Ši Cyrano versija nebeveikia. Atsisiųskite naują iš cyrano.help.",
    signed_out: "Reikia prisijungti iš naujo, Cyrano nustatymuose.",
    no_plan: "Jūsų paskyra neturi plano. Įveskite pakvietimo kodą Cyrano nustatymuose.",
    conversation_expired: "Praėjo per daug laiko. Paklauskite manęs dar kartą.",
    provider_key_refused: "DI teikėjas atmetė jūsų raktą. Patikrinkite jį Cyrano nustatymuose.",
    reasoning_level_refused: "DI teikėjas nepriima šiam modeliui pasirinkto mąstymo lygio. Pasirinkite kitą Cyrano nustatymuose.",
    screen_not_shared: "Nematau ekrano. Kad galėčiau padėti, turiu jį matyti: pabandykite dar kartą ir jį bendrinkite.",
    other_screen_shared: "Matau kitą ekraną. Pabandykite dar kartą ir pasirinkite ekraną, kuriame esu aš.",
    other: "Kažkas nepavyko. Netrukus pabandykite dar kartą.",
};
