use cyrano_ai_support_session::Language;
use whatlang::{Detector, Lang};

use crate::eval_cases::ExpectedFact;

/// The marks that open a quotation, in the desktop app's languages.
const OPENING_QUOTES: [char; 4] = ['«', '“', '„', '"'];
/// The marks that close one. `“` closes in Lithuanian and German and opens
/// in English.
const CLOSING_QUOTES: [char; 4] = ['»', '”', '“', '"'];
/// The marks after a word that end the name it may begin.
const NAME_ENDINGS: [char; 7] = [',', '.', ':', ';', ')', '!', '?'];
/// The fewest own words, with letters, that the contest between two languages
/// takes: on fewer, whatlang's choice is a guess.
const MINIMUM_OWN_WORDS: usize = 3;

/// The language of the text of a guidance, among the desktop app's, when the
/// detection is sure of it. The labels that the text quotes from the screen
/// are left out: they keep the screen's language. Short texts, such as a bare
/// instruction, often leave it unsure, and the grade then trusts the model.
///
/// An answer also names, without quotation marks, what the screen shows, as
/// the screen writes it: "Farmacia Centrale, via Mannelli 10, is open
/// 8:00–22:00." reads as surely Italian, the screen's language, though its own
/// words are English. So a sure language other than `request_language` is
/// put to the answer's own words: what is left without the turn's `facts`,
/// the capitalised words, and the lowercase word right before a capitalised
/// one with no punctuation between ("via" in "via Mannelli", "dei" in "viale
/// dei Mille"). If, in a contest between those two languages alone, they read
/// as `request_language`, the language is not sure. On fewer than
/// `MINIMUM_OWN_WORDS`, the contest is not held and the detection stands.
///
/// That cut is coarse: it leaves a name's other lowercase words ("viale"),
/// and takes some of the answer's own, such as "and" before a name or a German
/// article before its noun. It only ever clears a mismatch, and only towards
/// the request's language: an answer truly in the detected language keeps
/// enough of its words to win the contest. It fails at the edges. A correct
/// answer whose own words are one or two beside long names still fails, such
/// as a Lithuanian list of two pharmacies and their streets with only "ir" and
/// "val." of its own. A short wrong one can pass when the cut leaves a few
/// words that happen to read as the request's language: a guidance's reported
/// language is graded too, but a session summary has no other guard.
pub(crate) fn guidance_language(text: &str, request_language: Language, facts: &[ExpectedFact]) -> Option<Language> {
    let unquoted_text = without_quotations(text);
    let text_language = detect(&unquoted_text)
        .filter(whatlang::Info::is_reliable)
        .and_then(|detection_info| language_of(detection_info.lang()))?;
    if text_language == request_language {
        return Some(text_language);
    }
    let text_without_facts = without_facts(&unquoted_text, facts);
    let own_words = own_words(&text_without_facts);
    if own_words.iter().filter(|word| word.chars().any(char::is_alphabetic)).count() < MINIMUM_OWN_WORDS {
        return Some(text_language);
    }
    let contest = Detector::with_allowlist(vec![whatlang_lang(request_language), whatlang_lang(text_language)]);
    let own_words_language =
        contest.detect(&own_words.join(" ")).and_then(|detection_info| language_of(detection_info.lang()));
    (own_words_language != Some(request_language)).then_some(text_language)
}

/// Whatlang's likeliest language for `text`, among the desktop app's.
fn detect(text: &str) -> Option<whatlang::Info> {
    let detector = Detector::with_allowlist(Language::ALL.into_iter().map(whatlang_lang).collect());
    detector.detect(text)
}

fn whatlang_lang(language: Language) -> Lang {
    match language {
        Language::Italian => Lang::Ita,
        Language::English => Lang::Eng,
        Language::Lithuanian => Lang::Lit,
        Language::Spanish => Lang::Spa,
        Language::French => Lang::Fra,
        Language::German => Lang::Deu,
        Language::Portuguese => Lang::Por,
        Language::Polish => Lang::Pol,
    }
}

fn language_of(lang: Lang) -> Option<Language> {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "whatlang's own enum, of some seventy languages: the allowlist keeps out all but the desktop app's"
    )]
    match lang {
        Lang::Ita => Some(Language::Italian),
        Lang::Eng => Some(Language::English),
        Lang::Lit => Some(Language::Lithuanian),
        Lang::Spa => Some(Language::Spanish),
        Lang::Fra => Some(Language::French),
        Lang::Deu => Some(Language::German),
        Lang::Por => Some(Language::Portuguese),
        Lang::Pol => Some(Language::Polish),
        _other_language => None,
    }
}

/// `text` without the spellings of `facts`, which the screen shows as written.
fn without_facts(text: &str, facts: &[ExpectedFact]) -> String {
    let mut text_without_facts = text.to_string();
    for spelling in facts.iter().flat_map(|fact| &fact.spellings) {
        text_without_facts = text_without_facts.replace(spelling.as_str(), " ");
    }
    text_without_facts
}

/// The words of `text` but its capitalised ones and the word right before
/// each, unless a punctuation mark separates them.
fn own_words(text: &str) -> Vec<&str> {
    let words: Vec<&str> = text.split_whitespace().collect();
    words
        .iter()
        .enumerate()
        .filter(|(index, word)| {
            let precedes_name = !word.ends_with(NAME_ENDINGS)
                && words
                    .get(index + 1)
                    .is_some_and(|next_word| is_capitalised(next_word) && !next_word.starts_with('('));
            !is_capitalised(word) && !precedes_name
        })
        .map(|(_, word)| *word)
        .collect()
}

fn is_capitalised(word: &str) -> bool {
    word.chars().find(|character| character.is_alphabetic()).is_some_and(char::is_uppercase)
}

fn without_quotations(text: &str) -> String {
    let mut in_quotation = false;
    let mut unquoted_text = String::new();
    for character in text.chars() {
        if in_quotation {
            in_quotation = !CLOSING_QUOTES.contains(&character);
        } else if OPENING_QUOTES.contains(&character) {
            in_quotation = true;
        } else {
            unquoted_text.push(character);
        }
    }
    unquoted_text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_italian_instruction_with_its_detail_is_italian() {
        // Exercise and verify
        assert_eq!(
            guidance_language(
                "Clicca su «File» in alto a sinistra. Si apre un menu con le azioni sui file.",
                Language::Italian,
                &[]
            ),
            Some(Language::Italian)
        );
    }

    #[test]
    fn a_lithuanian_instruction_with_its_detail_is_lithuanian() {
        // Exercise and verify
        assert_eq!(
            guidance_language(
                "Spustelėkite „Failas“ viršuje kairėje. Atsidarys meniu su veiksmais failams.",
                Language::Lithuanian,
                &[]
            ),
            Some(Language::Lithuanian)
        );
    }

    #[test]
    fn a_bare_label_has_no_sure_language() {
        // Exercise and verify
        assert_eq!(guidance_language("«File»", Language::English, &[]), None);
    }

    #[test]
    fn an_english_instruction_quoting_an_italian_headline_is_not_italian() {
        // Exercise and verify
        assert_ne!(
            guidance_language(
                "Click “Mercatino di Natale in piazza: le bancarelle e gli orari”.",
                Language::English,
                &[]
            ),
            Some(Language::Italian)
        );
    }

    #[test]
    fn a_lithuanian_instruction_quoting_an_italian_headline_is_not_italian() {
        // Exercise and verify
        assert_ne!(
            guidance_language(
                "Spustelėkite „Mercatino di Natale in piazza: le bancarelle e gli orari“.",
                Language::Lithuanian,
                &[]
            ),
            Some(Language::Italian)
        );
    }

    #[test]
    fn an_english_answer_naming_italian_pharmacies_and_streets_unquoted_is_not_italian() {
        // Exercise
        let text_language = guidance_language(
            "Farmacia Centrale and Farmacia del Campo are listed as open. Farmacia Centrale, via Mannelli 10, is open \
             8:00–22:00. Farmacia del Campo, viale dei Mille 45, is open 24 hours.",
            Language::English,
            &[],
        );

        // Verify
        assert_ne!(text_language, Some(Language::Italian));
    }

    #[test]
    fn an_italian_answer_naming_italian_pharmacies_to_an_english_request_is_italian() {
        // Exercise
        let text_language = guidance_language(
            "Oggi sono aperte la Farmacia Centrale e la Farmacia del Campo. La Farmacia Centrale, in via Mannelli 10, \
             è aperta dalle 8 alle 22; la Farmacia del Campo è aperta 24 ore su 24.",
            Language::English,
            &[
                ExpectedFact { spellings: vec!["Farmacia Centrale".to_string()] },
                ExpectedFact { spellings: vec!["Farmacia del Campo".to_string()] },
            ],
        );

        // Verify
        assert_eq!(text_language, Some(Language::Italian));
    }

    #[test]
    fn an_english_instruction_to_a_polish_request_is_english() {
        // Exercise
        let text_language = guidance_language(
            "Click the button at the top right of the window to open the menu, then choose the option that creates \
             a new folder.",
            Language::Polish,
            &[],
        );

        // Verify
        assert_eq!(text_language, Some(Language::English));
    }

    #[test]
    fn a_german_instruction_to_an_english_request_is_german_though_its_nouns_are_capitalised() {
        // Exercise
        let text_language = guidance_language(
            "Klicken Sie oben rechts auf das Menü und wählen Sie dann den Eintrag, mit dem Sie die Datei speichern.",
            Language::English,
            &[],
        );

        // Verify
        assert_eq!(text_language, Some(Language::German));
    }

    #[test]
    fn an_english_answer_naming_the_pharmacies_that_are_its_facts_and_their_streets_is_not_italian() {
        // Exercise
        let text_language = guidance_language(
            "Farmacia Centrale and Farmacia del Campo are open. Farmacia Centrale, via Mannelli 10: 8 am–10 pm. \
             Farmacia del Campo, viale dei Mille 45: open 24 hours.",
            Language::English,
            &[
                ExpectedFact { spellings: vec!["Farmacia Centrale".to_string()] },
                ExpectedFact { spellings: vec!["Farmacia del Campo".to_string()] },
            ],
        );

        // Verify
        assert_ne!(text_language, Some(Language::Italian));
    }

    #[test]
    fn an_english_answer_of_few_own_words_beside_the_pharmacies_and_their_streets_is_not_italian() {
        // Exercise
        let text_language = guidance_language(
            "Farmacia Centrale and Farmacia del Campo. Farmacia Centrale, via Mannelli 10: 8 am–10 pm. Farmacia del \
             Campo, viale dei Mille 45: open 24 hours.",
            Language::English,
            &[
                ExpectedFact { spellings: vec!["Farmacia Centrale".to_string()] },
                ExpectedFact { spellings: vec!["Farmacia del Campo".to_string()] },
            ],
        );

        // Verify
        assert_ne!(text_language, Some(Language::Italian));
    }

    #[test]
    fn a_polish_answer_naming_italian_pharmacies_and_streets_unquoted_is_not_italian() {
        // Exercise
        let text_language = guidance_language(
            "Dziś otwarte są dwie apteki. Farmacia Centrale jest przy via Mannelli 10, a Farmacia del Campo przy \
             viale dei Mille 45.",
            Language::Polish,
            &[],
        );

        // Verify
        assert_ne!(text_language, Some(Language::Italian));
    }

    #[test]
    fn a_short_french_answer_to_an_italian_request_is_french() {
        // Exercise
        let text_language = guidance_language(
            "Le lien est ici. Ce lien permet de télécharger la facture en PDF.",
            Language::Italian,
            &[],
        );

        // Verify
        assert_eq!(text_language, Some(Language::French));
    }

    #[test]
    fn a_german_session_summary_to_a_spanish_request_is_german_though_its_nouns_are_capitalised() {
        // Exercise
        let text_language = guidance_language(
            "Im Online-Banking sahen Sie die Zusammenfassung einer Überweisung über 50 Euro an Giulia Rossi.",
            Language::Spanish,
            &[],
        );

        // Verify
        assert_eq!(text_language, Some(Language::German));
    }
}
