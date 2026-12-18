//! Cyrano's server, which reaches OpenAI with Cyrano's key when Cyrano is
//! the AI provider.

mod cloud_requirement_error;
mod cyrano_guidance;
mod wire_language;
mod wire_query_reason;

pub(crate) use cyrano_guidance::{cyrano_guidance, end_cyrano_conversation};
