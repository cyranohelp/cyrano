use crate::{Guidance, Language, QueryTokens};

/// The guidance model's guidance, with the language it wrote the guidance in:
/// the request's, when the request is in one of the desktop app's languages.
#[derive(Clone, Debug, PartialEq)]
pub struct GuidanceInLanguage {
    pub guidance: Guidance,
    pub language: Language,
    /// What the query cost, where the AI provider reports it to the desktop
    /// app: none through Cyrano's server, which keeps the count to itself.
    pub query_tokens: Option<QueryTokens>,
}
