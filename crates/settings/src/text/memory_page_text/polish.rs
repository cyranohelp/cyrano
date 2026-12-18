use cyrano_memory::AiSupportSessionAge;

use super::MemoryPageText;

pub(crate) const POLISH: MemoryPageText = MemoryPageText {
    title: "Pamięć",
    description: "Cyrano krótko zapamiętuje twoje ostatnie prośby, żeby następnym razem lepiej cię rozumieć. \
                  Wspomnienia zostają na tym komputerze: czyta je tylko AI, gdy prosisz ją o pomoc.",
    memory_period_label: "Pamiętaj przez",
    one_day: "1 dzień",
    seven_days: "7 dni",
    thirty_days: "30 dni",
    never: "Nigdy",
    contents_label: "Co pamięta",
    nothing_remembered: "Cyrano nic nie pamięta.",
    forget_everything: "Zapomnij wszystko",
    forget_question: "Cyrano zapomni wszystko, co pamięta. Tego nie można cofnąć.",
    confirm_forget: "Tak, zapomnij wszystko",
    cancel: "Anuluj",
    load_problem: "Nie udało się odczytać, co pamięta Cyrano.",
    forget_problem: "Nie udało się zapomnieć wszystkiego. Spróbuj ponownie.",
    ai_support_session_age: polish_ai_support_session_age,
    ending_done: "Gotowe",
    ending_unfinished: "Nieukończone",
    ending_could_not_help: "Nie udało się pomóc",
    request_quotes: ("„", "”"),
};

/// "Temu" follows the accusative: the singular after 1 alone; the plural
/// after 2 to 4, 22 to 24 and so on, but 12 to 14; the genitive plural
/// after the others.
fn polish_count(count: u64, [singular, plural, genitive_plural]: [&str; 3]) -> String {
    let word = match (count, count % 10, count % 100) {
        (1, _, _) => singular,
        (_, _, 12..=14) => genitive_plural,
        (_, 2..=4, _) => plural,
        _ => genitive_plural,
    };
    format!("{count} {word} temu")
}

fn polish_ai_support_session_age(ai_support_session_age: AiSupportSessionAge) -> String {
    match ai_support_session_age {
        AiSupportSessionAge::JustNow => "Przed chwilą".to_string(),
        AiSupportSessionAge::Minutes(minutes) => polish_count(minutes, ["minutę", "minuty", "minut"]),
        AiSupportSessionAge::Hours(hours) => polish_count(hours, ["godzinę", "godziny", "godzin"]),
        AiSupportSessionAge::Yesterday => "Wczoraj".to_string(),
        // Every count of days from 2 is "dni".
        AiSupportSessionAge::Days(days) => format!("{days} dni temu"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn polish_counts_take_the_case_of_their_number() {
        // Exercise
        let ai_support_session_ages: Vec<String> = [1, 3, 5, 12, 22, 25]
            .map(|minutes| polish_ai_support_session_age(AiSupportSessionAge::Minutes(minutes)))
            .to_vec();

        // Verify
        assert_eq!(
            ai_support_session_ages,
            ["1 minutę temu", "3 minuty temu", "5 minut temu", "12 minut temu", "22 minuty temu", "25 minut temu"]
        );
    }
}
