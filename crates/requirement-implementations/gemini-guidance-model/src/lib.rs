//! The guidance model of Google's Gemini API, reached with the user's
//! provider key. The desktop app writes the instructions and the queries with
//! `cyrano-guidance-prompt`, parses the answers, keeps the conversations,
//! and remembers them with `cyrano-memory`: Gemini keeps nothing, so every
//! query sends the turns before it again, with the model's thought
//! signatures.

mod gemini_answer;
mod gemini_generate_content;
mod gemini_guidance_conversation;
mod gemini_guidance_model;
mod gemini_request_body;
mod gemini_requirement_error;
mod thinking_level;

pub use gemini_guidance_model::GeminiGuidanceModel;
pub use thinking_level::ThinkingLevel;
