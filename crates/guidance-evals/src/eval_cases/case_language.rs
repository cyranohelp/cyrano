use cyrano_ai_support_session::Language;
use serde::Deserialize;

/// The language of a case's request, in which the model must guide.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum CaseLanguage {
    Italian,
    English,
    Lithuanian,
    Spanish,
    French,
    German,
    Portuguese,
    Polish,
}

impl CaseLanguage {
    pub(crate) fn language(self) -> Language {
        match self {
            CaseLanguage::Italian => Language::Italian,
            CaseLanguage::English => Language::English,
            CaseLanguage::Lithuanian => Language::Lithuanian,
            CaseLanguage::Spanish => Language::Spanish,
            CaseLanguage::French => Language::French,
            CaseLanguage::German => Language::German,
            CaseLanguage::Portuguese => Language::Portuguese,
            CaseLanguage::Polish => Language::Polish,
        }
    }

    /// Its ISO 639-1 code, as the benchmark names it.
    pub(crate) fn code(self) -> &'static str {
        match self {
            CaseLanguage::Italian => "it",
            CaseLanguage::English => "en",
            CaseLanguage::Lithuanian => "lt",
            CaseLanguage::Spanish => "es",
            CaseLanguage::French => "fr",
            CaseLanguage::German => "de",
            CaseLanguage::Portuguese => "pt",
            CaseLanguage::Polish => "pl",
        }
    }
}
