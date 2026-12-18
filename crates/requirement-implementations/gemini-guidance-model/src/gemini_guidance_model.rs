use std::sync::Arc;
use std::time::SystemTime;

use cyrano_ai_support_session::{GuidanceConversation, GuidanceModel};
use cyrano_guidance_prompt::Desktop;
use cyrano_memory::Memory;

use crate::gemini_generate_content::GeminiGenerateContent;
use crate::gemini_guidance_conversation::GeminiGuidanceConversation;
use crate::thinking_level::ThinkingLevel;

/// The guidance model of Gemini's API, guiding on one desktop, in the
/// language of each query, by the instructions of a template, and
/// remembering each AI support session in `memory`.
pub struct GeminiGuidanceModel {
    gemini_generate_content: Arc<GeminiGenerateContent>,
    desktop: Desktop,
    instructions_template: Arc<str>,
    memory: Memory,
}

impl GeminiGuidanceModel {
    /// Guides with `model`, reached with `provider_key`, thinking at
    /// `thinking_level`, with Gemini's priority inference if
    /// `priority_inference`.
    pub fn new(
        provider_key: String,
        model: String,
        thinking_level: ThinkingLevel,
        priority_inference: bool,
        desktop: Desktop,
        instructions_template: String,
        memory: Memory,
    ) -> GeminiGuidanceModel {
        GeminiGuidanceModel {
            gemini_generate_content: Arc::new(GeminiGenerateContent::new(
                provider_key,
                model,
                thinking_level,
                priority_inference,
            )),
            desktop,
            instructions_template: Arc::from(instructions_template),
            memory,
        }
    }
}

impl GuidanceModel for GeminiGuidanceModel {
    fn start_conversation(&self) -> Box<dyn GuidanceConversation> {
        Box::new(GeminiGuidanceConversation::new(
            Arc::clone(&self.gemini_generate_content),
            self.desktop,
            Arc::clone(&self.instructions_template),
            self.memory.clone(),
            Arc::new(self.memory.start_record(SystemTime::now())),
        ))
    }
}
