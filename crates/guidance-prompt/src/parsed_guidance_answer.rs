use cyrano_ai_support_session::{Guidance, Language};

/// The guidance model's answer, parsed: the guidance for the AI support
/// session, with the language the model wrote it in, and the session summary
/// for the memory.
#[derive(Clone, Debug, PartialEq)]
pub struct ParsedGuidanceAnswer {
    pub guidance: Guidance,
    pub language: Language,
    /// The model's note of the AI support session so far, which replaces the
    /// one before; none when the model left it blank.
    pub session_summary: Option<String>,
}
