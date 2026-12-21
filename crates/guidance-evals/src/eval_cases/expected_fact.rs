use cyrano_ai_support_session::{Guidance, Step};
use serde::Deserialize;

/// A fact that a turn's guidance must give the user, where the request asks
/// for a value that the screen shows, such as a time or an amount: the
/// spellings that pass, the first as the screen writes it. A spelling passes
/// anywhere in what the user reads or hears, whatever its letters' case and
/// its spaces, but not as part of a longer number.
#[derive(Debug, Deserialize)]
#[serde(transparent)]
pub(crate) struct ExpectedFact {
    pub(crate) spellings: Vec<String>,
}

impl ExpectedFact {
    /// The fact as the screen writes it. `EvalCase::check` refuses a fact
    /// without a spelling.
    pub(crate) fn name(&self) -> &str {
        &self.spellings[0]
    }

    /// Whether `guidance` gives the fact in its answer: the text and detail of
    /// an indication, the instruction and detail of a step, or the message of
    /// a done that announces it, as the desktop app shows and says nothing of
    /// one that does not. Suggested actions are offers, not answers.
    pub(crate) fn is_given_by(&self, guidance: &Guidance) -> bool {
        let answer_texts: Vec<&str> = match guidance {
            Guidance::Step(Step::Click(click_step)) => {
                [Some(click_step.instruction.as_str()), click_step.detail.as_deref()].into_iter().flatten().collect()
            }
            Guidance::Step(Step::Manual(manual_step)) => {
                [Some(manual_step.instruction.as_str()), manual_step.detail.as_deref()].into_iter().flatten().collect()
            }
            Guidance::Indication(indication) => {
                [Some(indication.text.as_str()), indication.detail.as_deref()].into_iter().flatten().collect()
            }
            Guidance::Done { message, announce: true } => message.as_deref().into_iter().collect(),
            Guidance::Done { announce: false, .. } => Vec::new(),
            Guidance::Wait | Guidance::CannotHelp => Vec::new(),
        };
        let answer_text = normalized(&answer_texts.join(" "));
        self.spellings.iter().any(|spelling| contains_spelling(&answer_text, &normalized(spelling)))
    }
}

/// `text` in lower case, with every kind of space as one plain space, every
/// dash as a hyphen and every apostrophe as a plain one: the languages' ways of
/// writing a number, a time or a date differ in these.
fn normalized(text: &str) -> String {
    let mut normalized_text = String::new();
    for character in text.chars().flat_map(char::to_lowercase) {
        let character = match character {
            '\u{a0}' | '\u{2007}' | '\u{2009}' | '\u{202f}' | '\t' | '\n' => ' ',
            '\u{2010}'..='\u{2015}' | '\u{2212}' => '-',
            '\u{2018}' | '\u{2019}' => '\'',
            other_character => other_character,
        };
        if character == ' ' && normalized_text.ends_with(' ') {
            continue;
        }
        normalized_text.push(character);
    }
    normalized_text
}

/// Whether `spelling` is in `text`, but not as part of a longer number: "8:40"
/// is not in "18:40", nor "20" in "2026".
fn contains_spelling(text: &str, spelling: &str) -> bool {
    let is_digit = |character: char| character.is_ascii_digit();
    text.match_indices(spelling).any(|(start, _)| {
        let digit_before = spelling.starts_with(is_digit) && text[..start].ends_with(is_digit);
        let digit_after = spelling.ends_with(is_digit) && text[start + spelling.len()..].starts_with(is_digit);
        !digit_before && !digit_after
    })
}

#[cfg(test)]
mod tests {
    use cyrano_ai_support_session::{Indication, PixelRect};

    use super::*;

    #[test]
    fn an_amount_in_the_detail_with_a_no_break_space_is_given() {
        // Setup SUT
        let expected_fact = ExpectedFact { spellings: vec!["84,30 €".to_string(), "84.30 €".to_string()] };

        // Exercise
        let is_given = expected_fact.is_given_by(&Guidance::Indication(Indication {
            text: "Ecco la bolletta.".to_string(),
            detail: Some("Devi pagare 84,30\u{a0}€ entro il 16 dicembre.".to_string()),
            target: PixelRect { x: 414.0, y: 321.0, width: 490.0, height: 126.0 },
            caution_level: None,
            suggested_actions: Vec::new(),
        }));

        // Verify
        assert!(is_given);
    }

    #[test]
    fn a_name_in_capital_letters_is_given() {
        // Setup SUT
        let expected_fact = ExpectedFact { spellings: vec!["Farmacia Centrale".to_string()] };

        // Exercise
        let is_given = expected_fact.is_given_by(&Guidance::Done {
            message: Some("The FARMACIA CENTRALE is open until 10 pm.".to_string()),
            announce: true,
        });

        // Verify
        assert!(is_given);
    }

    #[test]
    fn a_name_in_the_message_of_a_done_that_does_not_announce_it_is_not_given() {
        // Setup SUT
        let expected_fact = ExpectedFact { spellings: vec!["Farmacia Centrale".to_string()] };

        // Exercise
        let is_given = expected_fact.is_given_by(&Guidance::Done {
            message: Some("The Farmacia Centrale is open until 10 pm.".to_string()),
            announce: false,
        });

        // Verify
        assert!(!is_given);
    }

    #[test]
    fn a_time_inside_a_longer_time_is_not_given() {
        // Setup SUT
        let expected_fact = ExpectedFact { spellings: vec!["8:40".to_string()] };

        // Exercise
        let is_given = expected_fact.is_given_by(&Guidance::Indication(Indication {
            text: "Sono le 18:40.".to_string(),
            detail: None,
            target: PixelRect { x: 1560.0, y: 0.0, width: 97.0, height: 28.0 },
            caution_level: None,
            suggested_actions: Vec::new(),
        }));

        // Verify
        assert!(!is_given);
    }
}
