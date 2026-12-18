//! The guidance model of OpenAI's Responses API, reached with the user's
//! provider key or through Cyrano's server. The desktop app writes the
//! instructions and the queries with `cyrano-guidance-prompt`, parses the
//! answers, and remembers the conversations with `cyrano-memory`; OpenAI
//! keeps the responses that each query continues until the conversation
//! ends, which deletes them; the desktop app writes them down meanwhile, and
//! its next start deletes those that a quit or a failure left.

mod conversation_response_ids;
mod cyrano;
mod guidance_endpoint;
mod model_answer;
mod model_query;
mod openai;
mod openai_guidance_conversation;
mod openai_guidance_model;
mod responses_awaiting_deletion;

pub use guidance_endpoint::GuidanceEndpoint;
pub use openai::{OpenAiResponses, ReasoningEffort};
pub use openai_guidance_model::OpenAiGuidanceModel;
pub use responses_awaiting_deletion::ResponsesAwaitingDeletion;
