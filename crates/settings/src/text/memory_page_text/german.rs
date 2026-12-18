use cyrano_memory::AiSupportSessionAge;

use super::MemoryPageText;

pub(crate) const GERMAN: MemoryPageText = MemoryPageText {
    title: "Gedächtnis",
    description: "Cyrano merkt sich Ihre letzten Anfragen kurz zusammengefasst, um Sie beim nächsten Mal besser zu \
                  verstehen. Die Erinnerungen bleiben auf diesem Computer: Nur die KI liest sie, wenn Sie sie um \
                  Hilfe bitten.",
    memory_period_label: "Merken für",
    one_day: "1 Tag",
    seven_days: "7 Tage",
    thirty_days: "30 Tage",
    never: "Nie",
    contents_label: "Was er sich merkt",
    nothing_remembered: "Cyrano merkt sich nichts.",
    forget_everything: "Alles vergessen",
    forget_question: "Cyrano vergisst alles, was er sich merkt. Das lässt sich nicht rückgängig machen.",
    confirm_forget: "Ja, alles vergessen",
    cancel: "Abbrechen",
    load_problem: "Was Cyrano sich merkt, konnte nicht gelesen werden.",
    forget_problem: "Es konnte nicht alles vergessen werden. Versuchen Sie es erneut.",
    ai_support_session_age: german_ai_support_session_age,
    ending_done: "Erledigt",
    ending_unfinished: "Nicht beendet",
    ending_could_not_help: "Hilfe nicht möglich",
    request_quotes: ("„", "“"),
};

fn german_ai_support_session_age(ai_support_session_age: AiSupportSessionAge) -> String {
    match ai_support_session_age {
        AiSupportSessionAge::JustNow => "Gerade eben".to_string(),
        AiSupportSessionAge::Minutes(1) => "Vor 1 Minute".to_string(),
        AiSupportSessionAge::Minutes(minutes) => format!("Vor {minutes} Minuten"),
        AiSupportSessionAge::Hours(1) => "Vor 1 Stunde".to_string(),
        AiSupportSessionAge::Hours(hours) => format!("Vor {hours} Stunden"),
        AiSupportSessionAge::Yesterday => "Gestern".to_string(),
        AiSupportSessionAge::Days(days) => format!("Vor {days} Tagen"),
    }
}
