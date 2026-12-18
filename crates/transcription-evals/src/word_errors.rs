/// How far a transcript is from the expected text, in words: the fewest
/// words to substitute, insert or delete to turn one into the other, once
/// both are lowercased, hyphens dropped and every other character but
/// letters and digits made a space, so that neither case nor punctuation
/// counts, nor whether a word is hyphenated ("e-mail" and "email"). Their sum
/// over the expected words of several clips is the word error rate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct WordErrors {
    pub(crate) errors: usize,
    pub(crate) expected_words: usize,
}

impl WordErrors {
    pub(crate) fn between(expected_text: &str, transcript: &str) -> WordErrors {
        let expected_words = normalized_words(expected_text);
        let transcript_words = normalized_words(transcript);
        WordErrors { errors: edit_distance(&expected_words, &transcript_words), expected_words: expected_words.len() }
    }

    pub(crate) fn add(self, other: WordErrors) -> WordErrors {
        WordErrors { errors: self.errors + other.errors, expected_words: self.expected_words + other.expected_words }
    }

    /// The word error rate, in percent; none without expected words.
    pub(crate) fn rate_percent(self) -> Option<f64> {
        (self.expected_words > 0).then(|| self.errors as f64 * 100.0 / self.expected_words as f64)
    }
}

fn normalized_words(text: &str) -> Vec<String> {
    let spaced_text: String = text
        .chars()
        .flat_map(char::to_lowercase)
        .filter(|character| !matches!(character, '-' | '\u{2010}' | '\u{2011}'))
        .map(|character| if character.is_alphanumeric() { character } else { ' ' })
        .collect();
    spaced_text.split_whitespace().map(str::to_string).collect()
}

/// Levenshtein's distance between two lists of words.
fn edit_distance(expected_words: &[String], transcript_words: &[String]) -> usize {
    let mut previous_row: Vec<usize> = (0..=transcript_words.len()).collect();
    for (expected_index, expected_word) in expected_words.iter().enumerate() {
        let mut row = vec![expected_index + 1];
        for (transcript_index, transcript_word) in transcript_words.iter().enumerate() {
            let substitution = previous_row[transcript_index] + usize::from(expected_word != transcript_word);
            let deletion = previous_row[transcript_index + 1] + 1;
            let insertion = row[transcript_index] + 1;
            row.push(substitution.min(deletion).min(insertion));
        }
        previous_row = row;
    }
    previous_row[transcript_words.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_and_punctuation_are_not_errors() {
        // Exercise
        let word_errors = WordErrors::between("Come si ingrandisce il testo?", "come si ingrandisce il testo");

        // Verify
        assert_eq!(word_errors, WordErrors { errors: 0, expected_words: 5 });
    }

    #[test]
    fn a_wrong_word_is_one_error() {
        // Exercise
        let word_errors = WordErrors::between("Kaip padidinti tekstą?", "Kaip padidinti teksta?");

        // Verify
        assert_eq!(word_errors, WordErrors { errors: 1, expected_words: 3 });
    }

    #[test]
    fn a_missing_word_and_an_extra_word_are_an_error_each() {
        // Exercise
        let word_errors = WordErrors::between("Jak powiększyć tekst?", "Jak powiększyć ten tekst teraz");

        // Verify
        assert_eq!(word_errors, WordErrors { errors: 2, expected_words: 3 });
    }

    #[test]
    fn an_empty_transcript_misses_every_word() {
        // Exercise
        let word_errors = WordErrors::between("Wie drucke ich?", "");

        // Verify
        assert_eq!(word_errors, WordErrors { errors: 3, expected_words: 3 });
    }

    #[test]
    fn an_apostrophe_separates_words_alike_in_both_texts() {
        // Exercise
        let word_errors = WordErrors::between("Je n'arrive pas", "Je n’arrive pas");

        // Verify
        assert_eq!(word_errors.errors, 0);
    }

    #[test]
    fn a_hyphenated_word_is_the_same_word_unhyphenated() {
        // Exercise
        let word_errors = WordErrors::between("ao meu neto por email", "ao meu neto por e-mail");

        // Verify
        assert_eq!(word_errors.errors, 0);
    }

    #[test]
    fn the_rate_is_the_errors_over_the_expected_words() {
        // Exercise
        let rate_percent =
            WordErrors { errors: 1, expected_words: 4 }.add(WordErrors { errors: 1, expected_words: 6 }).rate_percent();

        // Verify
        assert_eq!(rate_percent, Some(20.0));
    }
}
