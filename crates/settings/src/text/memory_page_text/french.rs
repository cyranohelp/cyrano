use cyrano_memory::AiSupportSessionAge;

use super::MemoryPageText;

pub(crate) const FRENCH: MemoryPageText = MemoryPageText {
    title: "Mémoire",
    description: "Cyrano retient en bref vos demandes récentes, pour mieux vous comprendre la fois suivante. Les \
                  souvenirs restent sur cet ordinateur\u{a0}: seule l’IA les lit, quand vous lui demandez de l’aide.",
    memory_period_label: "Retenir pendant",
    one_day: "1 jour",
    seven_days: "7 jours",
    thirty_days: "30 jours",
    never: "Jamais",
    contents_label: "Ce qu’il retient",
    nothing_remembered: "Cyrano ne retient rien.",
    forget_everything: "Tout oublier",
    forget_question: "Cyrano oublie tout ce qu’il retient. C’est irréversible.",
    confirm_forget: "Oui, tout oublier",
    cancel: "Annuler",
    load_problem: "Impossible de lire ce que Cyrano retient.",
    forget_problem: "Impossible de tout oublier. Réessayez.",
    ai_support_session_age: french_ai_support_session_age,
    ending_done: "Terminé",
    ending_unfinished: "Inachevé",
    ending_could_not_help: "Aide impossible",
    request_quotes: ("«\u{a0}", "\u{a0}»"),
};

fn french_ai_support_session_age(ai_support_session_age: AiSupportSessionAge) -> String {
    match ai_support_session_age {
        AiSupportSessionAge::JustNow => "À l’instant".to_string(),
        AiSupportSessionAge::Minutes(1) => "Il y a 1\u{a0}minute".to_string(),
        AiSupportSessionAge::Minutes(minutes) => format!("Il y a {minutes}\u{a0}minutes"),
        AiSupportSessionAge::Hours(1) => "Il y a 1\u{a0}heure".to_string(),
        AiSupportSessionAge::Hours(hours) => format!("Il y a {hours}\u{a0}heures"),
        AiSupportSessionAge::Yesterday => "Hier".to_string(),
        AiSupportSessionAge::Days(days) => format!("Il y a {days}\u{a0}jours"),
    }
}
