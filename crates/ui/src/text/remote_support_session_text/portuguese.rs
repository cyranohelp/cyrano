use super::RemoteSupportSessionText;

// Portuguese puts no article before the helper's name, whose gender it does
// not know, and avoids the pronouns that would need it ("o", "a").
pub(crate) const PORTUGUESE: RemoteSupportSessionText = RemoteSupportSessionText {
    remote_support: "Ajuda à distância",
    not_connected_title: "Não consigo ligar-me",
    not_connected_hint_template: "A rede não o permite. {name} pode voltar a ligar-lhe daqui a pouco.",
    sees_screen: "Vê o seu ecrã e ouve a sua voz",
    ended_title: "A ajuda à distância terminou",
    ended_hint_template: "{name} já não vê o seu ecrã.",
    end: "Terminar",
    microphone_on: "Microfone ligado",
    microphone_off: "Microfone desligado",
    helper_call_title_template: "{name} está a ligar-lhe",
    helper_call_hint_template: "Se atender, {name} vai ver o seu ecrã e poderão falar.",
    missed_call_title_template: "{name} tentou falar consigo",
    missed_call_hint_template: "Se ainda precisar de ajuda, telefone a {name}.",
    decline: "Recusar",
    answer: "Atender",
};
