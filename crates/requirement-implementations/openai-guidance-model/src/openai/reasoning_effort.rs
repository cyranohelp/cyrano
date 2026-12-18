/// How much the guidance model reasons before it answers, as OpenAI's
/// Responses API takes it in `reasoning.effort`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReasoningEffort {
    /// No reasoning.
    None,
    /// The guidance model evals found GPT-6.1 Terra as accurate at low effort
    /// as at higher ones.
    Low,
    Medium,
    High,
}

impl ReasoningEffort {
    /// The value of `reasoning.effort`.
    pub(crate) fn wire_value(self) -> &'static str {
        match self {
            ReasoningEffort::None => "none",
            ReasoningEffort::Low => "low",
            ReasoningEffort::Medium => "medium",
            ReasoningEffort::High => "high",
        }
    }
}
