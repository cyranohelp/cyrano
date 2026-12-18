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
}
