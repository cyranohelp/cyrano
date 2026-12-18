use serde::{Deserialize, Serialize};

use crate::Language;

/// The configuration file's `language`: one the desktop app speaks, or the
/// operating system's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub enum LanguagePreference {
    /// The operating system's language when the desktop app speaks it, else
    /// English.
    #[default]
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "it")]
    Italian,
    #[serde(rename = "en")]
    English,
    #[serde(rename = "lt")]
    Lithuanian,
    #[serde(rename = "es")]
    Spanish,
    #[serde(rename = "fr")]
    French,
    #[serde(rename = "de")]
    German,
    #[serde(rename = "pt")]
    Portuguese,
    #[serde(rename = "pl")]
    Polish,
}

impl LanguagePreference {
    pub const ALL: [LanguagePreference; 9] = [
        LanguagePreference::Auto,
        LanguagePreference::Italian,
        LanguagePreference::English,
        LanguagePreference::Lithuanian,
        LanguagePreference::Spanish,
        LanguagePreference::French,
        LanguagePreference::German,
        LanguagePreference::Portuguese,
        LanguagePreference::Polish,
    ];

    /// The language it chooses, when the operating system's locale is
    /// `system_locale`.
    pub fn language(self, system_locale: Option<&str>) -> Language {
        match self {
            LanguagePreference::Auto => Language::of_locale(system_locale),
            LanguagePreference::Italian => Language::Italian,
            LanguagePreference::English => Language::English,
            LanguagePreference::Lithuanian => Language::Lithuanian,
            LanguagePreference::Spanish => Language::Spanish,
            LanguagePreference::French => Language::French,
            LanguagePreference::German => Language::German,
            LanguagePreference::Portuguese => Language::Portuguese,
            LanguagePreference::Polish => Language::Polish,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_follows_the_system_locale() {
        // Exercise and verify
        assert_eq!(LanguagePreference::Auto.language(Some("lt-LT")), Language::Lithuanian);
    }

    #[test]
    fn a_chosen_language_ignores_the_system_locale() {
        // Exercise and verify
        assert_eq!(LanguagePreference::English.language(Some("it-IT")), Language::English);
    }
}
