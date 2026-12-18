use super::SpokenText;

pub(super) const PORTUGUESE: SpokenText = SpokenText {
    not_heard: "Não percebi. Vamos tentar de novo: fale com calma, perto do computador.",
    still_looking: "Um momento, ainda estou a ver o ecrã: aguarde a minha resposta.",
    cannot_help: "Aqui não consigo ajudar. Experimente pedir-me de outra forma.",
    done: "Já está!",
    caution_warning: "Atenção.",
    manual_step_next_hint_template: "Quando terminar, clique em {next_button_label}.",
    click_step_next_hint_template: "Depois de clicar, carregue no meu botão {next_button_label}.",
    one_suggested_action_template: "{label}?",
    two_suggested_actions_template: "{first}, ou {second}?",
    allowance_exhausted: "O limite deste mês esgotou-se. Volto a ajudar no próximo mês.",
    desktop_app_outdated: "Esta versão do Cyrano já não funciona. Descarregue a nova em cyrano.help.",
    signed_out: "Tem de iniciar sessão de novo, nas definições do Cyrano.",
    no_plan: "A sua conta não tem plano. Introduza um código de convite nas definições do Cyrano.",
    conversation_expired: "Passou demasiado tempo. Pergunte-me de novo, por favor.",
    provider_key_refused: "O fornecedor de IA recusou a sua chave. Verifique-a nas definições do Cyrano.",
    reasoning_level_refused: "O fornecedor de IA não aceita o nível de raciocínio escolhido para este modelo. Escolha outro nas definições do Cyrano.",
    screen_not_shared: "Não vejo o ecrã. Para o ajudar, preciso de o ver: tente de novo e partilhe-o.",
    other_screen_shared: "Vejo o outro ecrã. Tente de novo e escolha o ecrã onde eu estou.",
    other: "Houve um problema. Tente de novo daqui a pouco.",
};
