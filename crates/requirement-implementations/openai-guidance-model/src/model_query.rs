use cyrano_ai_support_session::{Language, QueryReason};
use serde_json::Value;

/// One query of a conversation, as every endpoint takes it.
pub(crate) struct ModelQuery {
    pub(crate) language: Language,
    pub(crate) reason: QueryReason,
    pub(crate) instructions: String,
    pub(crate) answer_schema: Value,
    /// The response that this query continues, or none for the first.
    pub(crate) previous_response_id: Option<String>,
    pub(crate) screenshot_jpeg_base64: String,
    pub(crate) query_text: String,
}
