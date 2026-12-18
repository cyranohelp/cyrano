use serde::{Deserialize, Serialize};

/// How much the guidance model reasons before it answers: more is more
/// accurate, but slower and dearer. Each AI provider has its own name for it,
/// OpenAI's reasoning effort and Gemini's thinking level, and its own levels:
/// the entrypoint maps these four to them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub enum ReasoningLevel {
    #[serde(rename = "minimal")]
    Minimal,
    /// The guidance model evals found the default guidance models as
    /// accurate at it as at higher levels.
    #[default]
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

impl ReasoningLevel {
    /// In the settings window's order.
    pub const ALL: [ReasoningLevel; 4] =
        [ReasoningLevel::Minimal, ReasoningLevel::Low, ReasoningLevel::Medium, ReasoningLevel::High];
}
