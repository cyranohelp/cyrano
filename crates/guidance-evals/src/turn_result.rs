use std::time::Duration;

use cyrano_ai_support_session::{Guidance, QueryTokens};

use crate::grading::TurnGrade;

/// A turn played: the guidance it got, how long it took, and its grade.
pub(crate) struct TurnResult {
    pub(crate) screenshot: String,
    /// From the queries to the last answer, of all the votes.
    pub(crate) latency: Duration,
    /// The tokens of each of the turn's queries, one a vote, whose AI
    /// provider counted them.
    pub(crate) vote_tokens: Vec<QueryTokens>,
    /// The voted guidance, or none when no query got one: the grade's
    /// failure then holds the errors.
    pub(crate) guidance: Option<Guidance>,
    /// The session summary that the voted guidance's conversation left in
    /// its memory, if any.
    pub(crate) session_summary: Option<String>,
    pub(crate) turn_grade: TurnGrade,
}
