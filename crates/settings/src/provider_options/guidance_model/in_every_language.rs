use cyrano_configuration::Language;
use serde::Deserialize;

/// A value of each of the desktop app's languages, which the site's import
/// writes under the site's codes of them.
#[derive(Debug, Deserialize)]
pub(crate) struct InEveryLanguage<Value> {
    de: Value,
    en: Value,
    es: Value,
    fr: Value,
    it: Value,
    lt: Value,
    pl: Value,
    pt: Value,
}

impl<Value> InEveryLanguage<Value> {
    /// The value of `language`.
    pub(crate) fn of(&self, language: Language) -> &Value {
        match language {
            Language::Italian => &self.it,
            Language::English => &self.en,
            Language::Lithuanian => &self.lt,
            Language::Spanish => &self.es,
            Language::French => &self.fr,
            Language::German => &self.de,
            Language::Portuguese => &self.pt,
            Language::Polish => &self.pl,
        }
    }
}
