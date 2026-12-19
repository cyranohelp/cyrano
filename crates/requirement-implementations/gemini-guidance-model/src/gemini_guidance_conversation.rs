use std::sync::{Arc, Mutex, PoisonError};
use std::time::SystemTime;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use cyrano_ai_support_session::{
    Guidance, GuidanceConversation, GuidanceInLanguage, GuidanceQuery, Pending, RequirementError,
};
use cyrano_guidance_prompt::{
    Desktop, SentScreenshot, TargetConvention, earlier_ai_support_sessions_text, guidance_instructions,
    guidance_schema, parse_guidance_answer, query_text, remember_answer,
};
use cyrano_memory::{AiSupportSessionEnding, Memory, MemoryRecord};
use serde_json::Value;

use crate::gemini_answer::GeminiAnswer;
use crate::gemini_generate_content::GeminiGenerateContent;
use crate::gemini_request_body::{gemini_request_body, gemini_user_content};

/// Gemini's models give boxes in thousandths of the image, which they are
/// trained on, even when asked for pixels.
const TARGET_CONVENTION: TargetConvention = TargetConvention::Thousandths;

/// One AI support session's conversation. Gemini keeps nothing: the conversation keeps
/// the turns of every query with a valid answer, which each query sends
/// again before its own, so that a failed query can be sent again. Its first
/// query carries the earlier AI support sessions that the memory keeps, and
/// its memory record remembers what the user asked, how the AI support
/// session ended and the last session summary, and every query while the
/// memory keeps conversations.
pub(crate) struct GeminiGuidanceConversation {
    gemini_generate_content: Arc<GeminiGenerateContent>,
    desktop: Desktop,
    instructions_template: Arc<str>,
    memory: Memory,
    memory_record: Arc<MemoryRecord>,
    /// The user's and the model's turns, in the order Gemini takes them.
    contents: Arc<Mutex<Vec<Value>>>,
}

impl GeminiGuidanceConversation {
    pub(crate) fn new(
        gemini_generate_content: Arc<GeminiGenerateContent>,
        desktop: Desktop,
        instructions_template: Arc<str>,
        memory: Memory,
        memory_record: Arc<MemoryRecord>,
    ) -> Self {
        GeminiGuidanceConversation {
            gemini_generate_content,
            desktop,
            instructions_template,
            memory,
            memory_record,
            contents: Arc::new(Mutex::new(Vec::new())),
        }
    }
}

impl Drop for GeminiGuidanceConversation {
    /// Tells the memory record that the AI support session has ended, so
    /// that the answer to a query still in flight, which the user never
    /// sees, does not keep it as done.
    fn drop(&mut self) {
        self.memory_record.note_ai_support_session_ended();
    }
}

impl GuidanceConversation for GeminiGuidanceConversation {
    fn request_guidance(
        &mut self,
        guidance_query: GuidanceQuery,
    ) -> Pending<Result<GuidanceInLanguage, RequirementError>> {
        let gemini_generate_content = Arc::clone(&self.gemini_generate_content);
        let desktop = self.desktop;
        let instructions_template = Arc::clone(&self.instructions_template);
        let memory = self.memory.clone();
        let memory_record = Arc::clone(&self.memory_record);
        let contents = Arc::clone(&self.contents);
        Pending::spawn(move || {
            let screenshot = &guidance_query.screenshot;
            let sent_screenshot = SentScreenshot::of(screenshot).map_err(RequirementError::new)?;
            let instructions =
                guidance_instructions(&instructions_template, desktop, guidance_query.language, TARGET_CONVENTION);
            // The memory record keeps the query text without the earlier
            // sessions, which must not outlive their memory period there.
            let remembered_query_text =
                query_text(&guidance_query.reason, TARGET_CONVENTION, sent_screenshot.width, sent_screenshot.height);
            let query_text = earlier_ai_support_sessions_text(&guidance_query.reason, &memory, SystemTime::now())
                + &remembered_query_text;
            let screenshot_jpeg_base64 = STANDARD.encode(&sent_screenshot.jpeg);
            let user_content = gemini_user_content(&screenshot_jpeg_base64, &query_text);
            let mut query_contents = contents.lock().unwrap_or_else(PoisonError::into_inner).clone();
            query_contents.push(user_content.clone());
            let request_body = gemini_request_body(
                &instructions,
                &guidance_schema(TARGET_CONVENTION),
                &query_contents,
                gemini_generate_content.thinking_level,
                gemini_generate_content.priority_inference,
            );
            let response = gemini_generate_content.generate(&request_body)?;
            let gemini_answer = GeminiAnswer::of_response(&response).map_err(RequirementError::new)?;
            let answer_text = match &gemini_answer {
                GeminiAnswer::Answered { answer_text, .. } => Some(answer_text.as_str()),
                GeminiAnswer::Refused { .. } => None,
            };
            memory_record.append_exchange(&instructions, &remembered_query_text, &screenshot_jpeg_base64, answer_text);
            let (model_content, answer_text, query_tokens) = match gemini_answer {
                GeminiAnswer::Answered { model_content, answer_text, query_tokens } => {
                    (model_content, answer_text, query_tokens)
                }
                GeminiAnswer::Refused { query_tokens } => {
                    remember_answer(&memory_record, &guidance_query.reason, &Guidance::CannotHelp, None);
                    // A refusal writes nothing: the AI support session keeps the language it asked for.
                    let language = guidance_query.language;
                    return Ok(GuidanceInLanguage { guidance: Guidance::CannotHelp, language, query_tokens });
                }
            };
            let parsed_guidance_answer = parse_guidance_answer(
                &answer_text,
                TARGET_CONVENTION,
                (sent_screenshot.width, sent_screenshot.height),
                (screenshot.width, screenshot.height),
            )
            .map_err(RequirementError::new)?;
            contents.lock().unwrap_or_else(PoisonError::into_inner).extend([user_content, model_content]);
            remember_answer(
                &memory_record,
                &guidance_query.reason,
                &parsed_guidance_answer.guidance,
                parsed_guidance_answer.session_summary.as_deref(),
            );
            Ok(GuidanceInLanguage {
                guidance: parsed_guidance_answer.guidance,
                language: parsed_guidance_answer.language,
                query_tokens,
            })
        })
    }

    fn note_request_completed(&mut self) {
        self.memory_record.keep_ending(AiSupportSessionEnding::Done);
    }
}
