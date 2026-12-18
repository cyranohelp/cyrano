//! What the guidance models of every AI provider say to the model, and how
//! they read its answer: the answer is untrusted until it parses here.

mod desktop;
mod earlier_ai_support_sessions_text;
mod example_phrases;
mod guidance_instructions;
mod guidance_schema;
mod model_target;
mod parse_guidance_answer;
mod parse_session_summary;
mod parsed_guidance_answer;
mod query_text;
mod remember_answer;
mod sent_screenshot;
mod target_convention;

pub use desktop::Desktop;
pub use earlier_ai_support_sessions_text::earlier_ai_support_sessions_text;
pub use guidance_instructions::guidance_instructions;
pub use guidance_schema::guidance_schema;
pub use parse_guidance_answer::parse_guidance_answer;
pub use parse_session_summary::parse_session_summary;
pub use parsed_guidance_answer::ParsedGuidanceAnswer;
pub use query_text::query_text;
pub use remember_answer::remember_answer;
pub use sent_screenshot::SentScreenshot;
pub use target_convention::TargetConvention;
