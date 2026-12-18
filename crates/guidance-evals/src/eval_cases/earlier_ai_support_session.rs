use serde::Deserialize;

use crate::eval_cases::EarlierAiSupportSessionEnding;

/// An AI support session before the case's, of which the memory keeps what
/// the user asked, how it ended and its session summary, and which the
/// case's first query carries.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct EarlierAiSupportSession {
    /// How long before the case it started: less than 30 days.
    pub(crate) hours_ago: u64,
    /// What the user asked in it, first to last, in their own words.
    pub(crate) requests: Vec<String>,
    pub(crate) ending: EarlierAiSupportSessionEnding,
    pub(crate) session_summary: String,
}
