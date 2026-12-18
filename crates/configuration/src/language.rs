/// The language of everything the user sees and hears.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Italian,
    English,
    Lithuanian,
    Spanish,
    French,
    German,
    Portuguese,
    Polish,
}

impl Language {
    /// The language of a BCP 47 or POSIX locale such as `it-IT` or
    /// `lt_LT.UTF-8`: the locale's language when the desktop app speaks it,
    /// and English for any other or for none.
    pub fn of_locale(locale: Option<&str>) -> Language {
        let language_code = locale
            .and_then(|locale| locale.split(['-', '_', '.', '@']).next())
            .map(str::to_ascii_lowercase)
            .unwrap_or_default();
        match language_code.as_str() {
            "it" => Language::Italian,
            "lt" => Language::Lithuanian,
            "es" => Language::Spanish,
            "fr" => Language::French,
            "de" => Language::German,
            "pt" => Language::Portuguese,
            "pl" => Language::Polish,
            _other_language_code => Language::English,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_italian_locale_gives_italian() {
        // Exercise and verify
        assert_eq!(Language::of_locale(Some("it-IT")), Language::Italian);
    }

    #[test]
    fn a_posix_lithuanian_locale_gives_lithuanian() {
        // Exercise and verify
        assert_eq!(Language::of_locale(Some("lt_LT.UTF-8")), Language::Lithuanian);
    }

    #[test]
    fn a_locale_of_another_language_gives_english() {
        // Exercise and verify
        assert_eq!(Language::of_locale(Some("nl-NL")), Language::English);
    }

    #[test]
    fn no_locale_gives_english() {
        // Exercise and verify
        assert_eq!(Language::of_locale(None), Language::English);
    }
}
