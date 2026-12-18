use super::AdvancedPageText;

pub(crate) const PORTUGUESE: AdvancedPageText = AdvancedPageText {
    title: "Avançado",
    additional_instructions_label: "Instruções adicionais",
    additional_instructions_note: "O Cyrano lê estas instruções em cada pedido. Escreva, por exemplo, que impressora \
                                   tem, que programas usa ou como prefere que ele lhe mostre os passos.",
    additional_instructions_load_problem: "Não foi possível ler as instruções adicionais, por isso não podem ser \
                                           editadas aqui.",
    additional_instructions_location_problem: "Não foi possível ler as definições, por isso não se sabe onde estão \
                                               as instruções adicionais e não podem ser editadas aqui.",
    guidance_instructions_label: "Instruções",
    guidance_instructions_note: "O que o modelo recebe em cada pedido. As palavras entre chavetas são preenchidas no início de cada conversa.",
    guidance_instructions_load_problem: "Não foi possível ler as instruções, por isso não podem ser editadas aqui.",
    restore_default: "Repor o original",
};
