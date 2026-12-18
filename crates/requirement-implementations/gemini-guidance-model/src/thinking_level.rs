/// How much the guidance model thinks before it answers, as Gemini's API
/// takes it in `thinkingConfig.thinkingLevel`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThinkingLevel {
    /// The guidance model evals ran Gemini's models at low thinking, which
    /// guided as well as OpenAI's at low effort.
    Low,
    Medium,
    High,
}

impl ThinkingLevel {
    /// The value of `thinkingConfig.thinkingLevel`.
    pub(crate) fn wire_value(self) -> &'static str {
        match self {
            ThinkingLevel::Low => "LOW",
            ThinkingLevel::Medium => "MEDIUM",
            ThinkingLevel::High => "HIGH",
        }
    }
}
