use cyrano_ai_support_session::Language;
use whatlang::{Detector, Lang};

/// The marks that open a quotation, in the desktop app's languages.
const OPENING_QUOTES: [char; 4] = ['«', '“', '„', '"'];
/// The marks that close one. `“` closes in Lithuanian and German and opens
/// in English.
const CLOSING_QUOTES: [char; 4] = ['»', '”', '“', '"'];

/// The language of the text of a guidance, among the desktop app's, when the
/// detection is sure of it. The labels that the text quotes from the screen
/// are left out: they keep the screen's language. Short texts, such as a bare
/// instruction, often leave it unsure, and the grade then trusts the model.
pub(crate) fn guidance_language(text: &str) -> Option<Language> {
    let detector = Detector::with_allowlist(vec![
        Lang::Ita,
        Lang::Eng,
        Lang::Lit,
        Lang::Spa,
        Lang::Fra,
        Lang::Deu,
        Lang::Por,
        Lang::Pol,
    ]);
    let detection_info = detector.detect(&without_quotations(text)).filter(whatlang::Info::is_reliable)?;
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "whatlang's own enum, of some seventy languages: the allowlist keeps out all but the desktop app's"
    )]
    match detection_info.lang() {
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
            guidance_language("Clicca su «File» in alto a sinistra. Si apre un menu con le azioni sui file."),
            Some(Language::Italian)
        );
    }

    #[test]
    fn a_lithuanian_instruction_with_its_detail_is_lithuanian() {
        // Exercise and verify
        assert_eq!(
            guidance_language("Spustelėkite „Failas“ viršuje kairėje. Atsidarys meniu su veiksmais failams."),
            Some(Language::Lithuanian)
        );
    }

    #[test]
    fn a_bare_label_has_no_sure_language() {
        // Exercise and verify
        assert_eq!(guidance_language("«File»"), None);
    }

    #[test]
    fn an_english_instruction_quoting_an_italian_headline_is_not_italian() {
        // Exercise and verify
        assert_ne!(
            guidance_language("Click “Mercatino di Natale in piazza: le bancarelle e gli orari”."),
            Some(Language::Italian)
        );
    }

    #[test]
    fn a_lithuanian_instruction_quoting_an_italian_headline_is_not_italian() {
        // Exercise and verify
        assert_ne!(
            guidance_language("Spustelėkite „Mercatino di Natale in piazza: le bancarelle e gli orari“."),
            Some(Language::Italian)
        );
    }
}
