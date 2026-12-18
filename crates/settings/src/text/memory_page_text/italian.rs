use cyrano_memory::AiSupportSessionAge;

use super::MemoryPageText;

pub(crate) const ITALIAN: MemoryPageText = MemoryPageText {
    title: "Memoria",
    description: "Cyrano ricorda in breve le tue richieste recenti, per capirti meglio la volta dopo. I ricordi \
                  restano su questo computer: li legge solo l’AI, quando le chiedi aiuto.",
    memory_period_label: "Ricorda per",
    one_day: "1 giorno",
    seven_days: "7 giorni",
    thirty_days: "30 giorni",
    never: "Mai",
    contents_label: "Cosa ricorda",
    nothing_remembered: "Cyrano non ricorda niente.",
    forget_everything: "Dimentica tutto",
    forget_question: "Cyrano dimentica tutto quello che ricorda. Non si può annullare.",
    confirm_forget: "Sì, dimentica tutto",
    cancel: "Annulla",
    load_problem: "Non riesco a leggere quello che Cyrano ricorda.",
    forget_problem: "Non sono riuscito a dimenticare tutto. Riprova.",
    ai_support_session_age: italian_ai_support_session_age,
    ending_done: "Fatto",
    ending_unfinished: "Non finito",
    ending_could_not_help: "Aiuto non riuscito",
    request_quotes: ("«", "»"),
};

fn italian_ai_support_session_age(ai_support_session_age: AiSupportSessionAge) -> String {
    match ai_support_session_age {
        AiSupportSessionAge::JustNow => "Adesso".to_string(),
        AiSupportSessionAge::Minutes(1) => "1 minuto fa".to_string(),
        AiSupportSessionAge::Minutes(minutes) => format!("{minutes} minuti fa"),
        AiSupportSessionAge::Hours(1) => "1 ora fa".to_string(),
        AiSupportSessionAge::Hours(hours) => format!("{hours} ore fa"),
        AiSupportSessionAge::Yesterday => "Ieri".to_string(),
        AiSupportSessionAge::Days(days) => format!("{days} giorni fa"),
    }
}
