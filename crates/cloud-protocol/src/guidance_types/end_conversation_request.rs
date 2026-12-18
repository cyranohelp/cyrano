use serde::{Deserialize, Serialize};

/// Ends an AI support session's conversation, once the AI support session has ended: the server
/// deletes the responses that the guidance model keeps. A response that is
/// no longer kept ends all the same.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct EndConversationRequest {
    /// The [`GuidanceAnswer`](crate::GuidanceAnswer)s' `response_id`, at most
    /// [`EndConversationRequest::MAXIMUM_RESPONSES`].
    pub response_ids: Vec<String>,
}

impl EndConversationRequest {
    /// More than an AI support session's queries can ever answer: its steps, its waits
    /// and their retries.
    pub const MAXIMUM_RESPONSES: usize = 200;
}
