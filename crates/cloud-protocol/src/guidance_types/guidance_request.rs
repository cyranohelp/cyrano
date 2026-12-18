use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{Language, QueryReason};

/// Asks the guidance model about one screenshot. The desktop app writes the
/// instructions, the answer's schema and the query's text, and parses the
/// answer; the server chooses the model, which keeps the conversation under
/// the ID of each response. A failed request can be
/// sent again unchanged: it continues the same response.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct GuidanceRequest {
    /// The language that the AI support session speaks when it asks, which the model
    /// writes in when it cannot tell the request's.
    pub language: Language,
    /// Why the desktop app asks.
    pub reason: QueryReason,
    /// The guidance model's system instructions, sent with every query: the
    /// model does not keep them from one response to the next.
    pub instructions: String,
    /// The JSON Schema that the answer follows, in the subset of OpenAI's
    /// structured outputs.
    pub answer_schema: Value,
    /// The [`GuidanceAnswer`](crate::GuidanceAnswer)'s `response_id` that this
    /// query continues; none for an AI support session's first query.
    pub previous_response_id: Option<String>,
    /// The screenshot as the model sees it: a JPEG, in base64.
    pub screenshot_jpeg_base64: String,
    /// The text beside the screenshot.
    pub query_text: String,
}
