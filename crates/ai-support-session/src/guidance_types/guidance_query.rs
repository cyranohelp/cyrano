use crate::{Language, QueryReason, Screenshot};

/// What the AI support session sends to a guidance conversation for one screenshot.
#[derive(Clone, Debug, PartialEq)]
pub struct GuidanceQuery {
    pub reason: QueryReason,
    pub screenshot: Screenshot,
    /// The language to guide in when the request is in none of the desktop app's
    /// languages: the one the AI support session speaks.
    pub language: Language,
}
