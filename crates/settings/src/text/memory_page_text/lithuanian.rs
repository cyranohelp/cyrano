use cyrano_memory::AiSupportSessionAge;

use super::MemoryPageText;

pub(crate) const LITHUANIAN: MemoryPageText = MemoryPageText {
    title: "Atmintis",
    description: "Cyrano trumpai įsimena jūsų naujausius prašymus, kad kitą kartą jus geriau suprastų. Prisiminimai \
                  lieka šiame kompiuteryje: juos skaito tik DI, kai paprašote jo pagalbos.",
    memory_period_label: "Prisiminti",
    one_day: "1 dieną",
    seven_days: "7 dienas",
    thirty_days: "30 dienų",
    never: "Niekada",
    contents_label: "Ką prisimena",
    nothing_remembered: "Cyrano nieko neprisimena.",
    forget_everything: "Pamiršti viską",
    forget_question: "Cyrano pamirš viską, ką prisimena. To atšaukti negalima.",
    confirm_forget: "Taip, pamiršti viską",
    cancel: "Atšaukti",
    load_problem: "Nepavyko perskaityti, ką Cyrano prisimena.",
    forget_problem: "Nepavyko visko pamiršti. Bandykite dar kartą.",
    ai_support_session_age: lithuanian_ai_support_session_age,
    ending_done: "Atlikta",
    ending_unfinished: "Nebaigta",
    ending_could_not_help: "Nepavyko padėti",
    request_quotes: ("„", "“"),
};

/// "Prieš" takes the accusative: the singular after 1, 21, 31 and so on
/// but 11; the plural after 2 to 9, but 12 to 19; the genitive plural
/// after 10 to 20 and the tens.
fn lithuanian_count(count: u64, [singular, plural, genitive_plural]: [&str; 3]) -> String {
    let word = match (count % 10, count % 100) {
        (_, 11..=19) | (0, _) => genitive_plural,
        (1, _) => singular,
        _ => plural,
    };
    format!("Prieš {count} {word}")
}

fn lithuanian_ai_support_session_age(ai_support_session_age: AiSupportSessionAge) -> String {
    match ai_support_session_age {
        AiSupportSessionAge::JustNow => "Ką tik".to_string(),
        AiSupportSessionAge::Minutes(minutes) => lithuanian_count(minutes, ["minutę", "minutes", "minučių"]),
        AiSupportSessionAge::Hours(hours) => lithuanian_count(hours, ["valandą", "valandas", "valandų"]),
        AiSupportSessionAge::Yesterday => "Vakar".to_string(),
        AiSupportSessionAge::Days(days) => lithuanian_count(days, ["dieną", "dienas", "dienų"]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lithuanian_counts_take_the_case_of_their_number() {
        // Exercise
        let ai_support_session_ages: Vec<String> = [1, 2, 10, 11, 21, 22, 30]
            .map(|days| lithuanian_ai_support_session_age(AiSupportSessionAge::Days(days)))
            .to_vec();

        // Verify
        assert_eq!(
            ai_support_session_ages,
            [
                "Prieš 1 dieną",
                "Prieš 2 dienas",
                "Prieš 10 dienų",
                "Prieš 11 dienų",
                "Prieš 21 dieną",
                "Prieš 22 dienas",
                "Prieš 30 dienų",
            ]
        );
    }
}
