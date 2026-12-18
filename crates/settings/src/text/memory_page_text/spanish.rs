use cyrano_memory::AiSupportSessionAge;

use super::MemoryPageText;

pub(crate) const SPANISH: MemoryPageText = MemoryPageText {
    title: "Memoria",
    description: "Cyrano recuerda de forma resumida tus peticiones recientes, para entenderte mejor la próxima vez. \
                  Los recuerdos se quedan en este ordenador: solo los lee la IA, cuando le pides ayuda.",
    memory_period_label: "Recordar durante",
    one_day: "1 día",
    seven_days: "7 días",
    thirty_days: "30 días",
    never: "Nunca",
    contents_label: "Qué recuerda",
    nothing_remembered: "Cyrano no recuerda nada.",
    forget_everything: "Olvidar todo",
    forget_question: "Cyrano olvida todo lo que recuerda. No se puede deshacer.",
    confirm_forget: "Sí, olvidar todo",
    cancel: "Cancelar",
    load_problem: "No se ha podido leer lo que Cyrano recuerda.",
    forget_problem: "No se ha podido olvidar todo. Inténtalo de nuevo.",
    ai_support_session_age: spanish_ai_support_session_age,
    ending_done: "Hecho",
    ending_unfinished: "Sin terminar",
    ending_could_not_help: "No se ha podido ayudar",
    request_quotes: ("«", "»"),
};

fn spanish_ai_support_session_age(ai_support_session_age: AiSupportSessionAge) -> String {
    match ai_support_session_age {
        AiSupportSessionAge::JustNow => "Ahora mismo".to_string(),
        AiSupportSessionAge::Minutes(1) => "Hace 1 minuto".to_string(),
        AiSupportSessionAge::Minutes(minutes) => format!("Hace {minutes} minutos"),
        AiSupportSessionAge::Hours(1) => "Hace 1 hora".to_string(),
        AiSupportSessionAge::Hours(hours) => format!("Hace {hours} horas"),
        AiSupportSessionAge::Yesterday => "Ayer".to_string(),
        AiSupportSessionAge::Days(days) => format!("Hace {days} días"),
    }
}
