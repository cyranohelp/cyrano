use crate::{Guidance, Language};

/// The guidance model's guidance, with the language it wrote the guidance in:
/// the request's, when the request is in one of the desktop app's languages.
#[derive(Clone, Debug, PartialEq)]
pub struct GuidanceInLanguage {
    pub guidance: Guidance,
    pub language: Language,
}
