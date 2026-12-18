use cyrano_memory::AiSupportSessionAge;

use super::MemoryPageText;

pub(crate) const PORTUGUESE: MemoryPageText = MemoryPageText {
    title: "Memória",
    description: "O Cyrano recorda em resumo os seus pedidos recentes, para o compreender melhor da próxima vez. As \
                  memórias ficam neste computador: só a IA as lê, quando lhe pede ajuda.",
    memory_period_label: "Recordar durante",
    one_day: "1 dia",
    seven_days: "7 dias",
    thirty_days: "30 dias",
    never: "Nunca",
    contents_label: "O que recorda",
    nothing_remembered: "O Cyrano não recorda nada.",
    forget_everything: "Esquecer tudo",
    forget_question: "O Cyrano esquece tudo o que recorda. Não é possível anular.",
    confirm_forget: "Sim, esquecer tudo",
    cancel: "Cancelar",
    load_problem: "Não foi possível ler o que o Cyrano recorda.",
    forget_problem: "Não foi possível esquecer tudo. Tente novamente.",
    ai_support_session_age: portuguese_ai_support_session_age,
    ending_done: "Feito",
    ending_unfinished: "Por terminar",
    ending_could_not_help: "Não foi possível ajudar",
    request_quotes: ("«", "»"),
};

fn portuguese_ai_support_session_age(ai_support_session_age: AiSupportSessionAge) -> String {
    match ai_support_session_age {
        AiSupportSessionAge::JustNow => "Agora mesmo".to_string(),
        AiSupportSessionAge::Minutes(1) => "Há 1 minuto".to_string(),
        AiSupportSessionAge::Minutes(minutes) => format!("Há {minutes} minutos"),
        AiSupportSessionAge::Hours(1) => "Há 1 hora".to_string(),
        AiSupportSessionAge::Hours(hours) => format!("Há {hours} horas"),
        AiSupportSessionAge::Yesterday => "Ontem".to_string(),
        AiSupportSessionAge::Days(days) => format!("Há {days} dias"),
    }
}
