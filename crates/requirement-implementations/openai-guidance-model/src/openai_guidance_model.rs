use std::sync::Arc;
use std::time::SystemTime;

use cyrano_ai_support_session::{GuidanceConversation, GuidanceModel};
use cyrano_guidance_prompt::Desktop;
use cyrano_memory::Memory;

use crate::openai_guidance_conversation::OpenAiGuidanceConversation;
use crate::{GuidanceEndpoint, ResponsesAwaitingDeletion};

/// The guidance model of OpenAI's Responses API, guiding on one desktop,
/// in the language of each query, by the instructions of a template,
/// remembering each AI support session in `memory`, and writing down its
/// responses in `responses_awaiting_deletion` until its end deletes them.
pub struct OpenAiGuidanceModel {
    guidance_endpoint: Arc<GuidanceEndpoint>,
    desktop: Desktop,
    instructions_template: Arc<str>,
    memory: Memory,
    responses_awaiting_deletion: ResponsesAwaitingDeletion,
}

impl OpenAiGuidanceModel {
    pub fn new(
        guidance_endpoint: GuidanceEndpoint,
        desktop: Desktop,
        instructions_template: String,
        memory: Memory,
        responses_awaiting_deletion: ResponsesAwaitingDeletion,
    ) -> OpenAiGuidanceModel {
        OpenAiGuidanceModel {
            guidance_endpoint: Arc::new(guidance_endpoint),
            desktop,
            instructions_template: Arc::from(instructions_template),
            memory,
            responses_awaiting_deletion,
        }
    }
}

impl GuidanceModel for OpenAiGuidanceModel {
    fn start_conversation(&self) -> Box<dyn GuidanceConversation> {
        Box::new(OpenAiGuidanceConversation::new(
            Arc::clone(&self.guidance_endpoint),
            self.desktop,
            Arc::clone(&self.instructions_template),
            self.memory.clone(),
            Arc::new(self.memory.start_record(SystemTime::now())),
            self.responses_awaiting_deletion.start_conversation(&self.guidance_endpoint),
        ))
    }
}
