use cyrano_memory::AiSupportSessionAge;

use super::MemoryPageText;

pub(crate) const ENGLISH: MemoryPageText = MemoryPageText {
    title: "Memory",
    description: "Cyrano briefly remembers your recent requests, to understand you better next time. The memories \
                  stay on this computer: only the AI reads them, when you ask it for help.",
    memory_period_label: "Remember for",
    one_day: "1 day",
    seven_days: "7 days",
    thirty_days: "30 days",
    never: "Never",
    contents_label: "What it remembers",
    nothing_remembered: "Cyrano remembers nothing.",
    forget_everything: "Forget everything",
    forget_question: "Cyrano forgets everything it remembers. This cannot be undone.",
    confirm_forget: "Yes, forget everything",
    cancel: "Cancel",
    load_problem: "What Cyrano remembers could not be read.",
    forget_problem: "Not everything could be forgotten. Try again.",
    ai_support_session_age: english_ai_support_session_age,
    ending_done: "Done",
    ending_unfinished: "Not finished",
    ending_could_not_help: "Could not help",
    request_quotes: ("“", "”"),
};

fn english_ai_support_session_age(ai_support_session_age: AiSupportSessionAge) -> String {
    match ai_support_session_age {
        AiSupportSessionAge::JustNow => "Just now".to_string(),
        AiSupportSessionAge::Minutes(1) => "1 minute ago".to_string(),
        AiSupportSessionAge::Minutes(minutes) => format!("{minutes} minutes ago"),
        AiSupportSessionAge::Hours(1) => "1 hour ago".to_string(),
        AiSupportSessionAge::Hours(hours) => format!("{hours} hours ago"),
        AiSupportSessionAge::Yesterday => "Yesterday".to_string(),
        AiSupportSessionAge::Days(days) => format!("{days} days ago"),
    }
}
