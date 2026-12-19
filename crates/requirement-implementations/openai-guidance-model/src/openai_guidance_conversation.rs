use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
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

use crate::GuidanceEndpoint;
use crate::conversation_response_ids::ConversationResponseIds;
use crate::model_answer::ModelAnswer;
use crate::model_query::ModelQuery;

/// OpenAI's models give targets in the pixels of the image sent.
const TARGET_CONVENTION: TargetConvention = TargetConvention::ImagePixels;

/// One AI support session's conversation. OpenAI keeps its responses, and each query
/// continues the last one with a valid answer, so that a failed query can be
/// sent again. Its first query carries the earlier AI support sessions that
/// the memory keeps, and its memory record remembers what the user asked, how
/// the AI support session ended and the last session summary, and every
/// query while the memory keeps conversations.
pub(crate) struct OpenAiGuidanceConversation {
    guidance_endpoint: Arc<GuidanceEndpoint>,
    desktop: Desktop,
    instructions_template: Arc<str>,
    memory: Memory,
    memory_record: Arc<MemoryRecord>,
    response_chain: Arc<Mutex<ResponseChain>>,
    /// Every query in flight holds a clone of this sender, and the
    /// conversation holds it too: the receiver below disconnects once the
    /// conversation is dropped and all its queries have finished.
    query_in_flight_sender: Sender<()>,
    /// Taken by the drop, which deletes the responses only after it
    /// disconnects: a response that comes after the deletion would stay.
    queries_finished_receiver: Option<Receiver<()>>,
}

/// The responses that OpenAI keeps for the conversation.
struct ResponseChain {
    /// The last response with a valid answer, which the next query continues.
    previous_response_id: Option<String>,
    /// Every response, to delete when the conversation ends, written down
    /// for the next start to delete if it does not.
    conversation_response_ids: ConversationResponseIds,
}

impl OpenAiGuidanceConversation {
    pub(crate) fn new(
        guidance_endpoint: Arc<GuidanceEndpoint>,
        desktop: Desktop,
        instructions_template: Arc<str>,
        memory: Memory,
        memory_record: Arc<MemoryRecord>,
        conversation_response_ids: ConversationResponseIds,
    ) -> Self {
        let (query_in_flight_sender, queries_finished_receiver) = mpsc::channel();
        OpenAiGuidanceConversation {
            guidance_endpoint,
            desktop,
            instructions_template,
            memory,
            memory_record,
            response_chain: Arc::new(Mutex::new(ResponseChain {
                previous_response_id: None,
                conversation_response_ids,
            })),
            query_in_flight_sender,
            queries_finished_receiver: Some(queries_finished_receiver),
        }
    }
}

impl Drop for OpenAiGuidanceConversation {
    /// Tells the memory record that the AI support session has ended, so
    /// that the answer to a query still in flight, which the user never
    /// sees, does not keep it as done. Then deletes the conversation's
    /// responses, once every query in flight has finished, on a thread of
    /// its own: the AI support session drops it on its own thread, which
    /// must not wait.
    fn drop(&mut self) {
        self.memory_record.note_ai_support_session_ended();
        // Always there: the option only lets the drop, which runs once, move
        // the receiver to its thread.
        let Some(queries_finished_receiver) = self.queries_finished_receiver.take() else {
            return;
        };
        let guidance_endpoint = Arc::clone(&self.guidance_endpoint);
        let response_chain = Arc::clone(&self.response_chain);
        thread::spawn(move || {
            // Nothing is ever sent: `recv` returns once every sender, the
            // conversation's and its queries', is dropped.
            let _ = queries_finished_receiver.recv();
            response_chain
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .conversation_response_ids
                .delete(&guidance_endpoint);
        });
    }
}

impl GuidanceConversation for OpenAiGuidanceConversation {
    fn request_guidance(
        &mut self,
        guidance_query: GuidanceQuery,
    ) -> Pending<Result<GuidanceInLanguage, RequirementError>> {
        let guidance_endpoint = Arc::clone(&self.guidance_endpoint);
        let desktop = self.desktop;
        let instructions_template = Arc::clone(&self.instructions_template);
        let memory = self.memory.clone();
        let memory_record = Arc::clone(&self.memory_record);
        let response_chain = Arc::clone(&self.response_chain);
        let query_in_flight_sender = self.query_in_flight_sender.clone();
        Pending::spawn(move || {
            let _query_in_flight_sender = query_in_flight_sender;
            let screenshot = &guidance_query.screenshot;
            let sent_screenshot = SentScreenshot::of(screenshot).map_err(RequirementError::new)?;
            // The memory record keeps the query text without the earlier
            // sessions, which must not outlive their memory period there.
            let remembered_query_text =
                query_text(&guidance_query.reason, TARGET_CONVENTION, sent_screenshot.width, sent_screenshot.height);
            let model_query = ModelQuery {
                language: guidance_query.language,
                instructions: guidance_instructions(
                    &instructions_template,
                    desktop,
                    guidance_query.language,
                    TARGET_CONVENTION,
                ),
                answer_schema: guidance_schema(TARGET_CONVENTION),
                previous_response_id: response_chain
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .previous_response_id
                    .clone(),
                screenshot_jpeg_base64: STANDARD.encode(&sent_screenshot.jpeg),
                query_text: earlier_ai_support_sessions_text(&guidance_query.reason, &memory, SystemTime::now())
                    + &remembered_query_text,
                reason: guidance_query.reason,
            };
            let model_answer = guidance_endpoint.answer(&model_query)?;
            remember_exchange(&memory_record, &model_query, &remembered_query_text, &model_answer);
            let (response_id, answer_text, query_tokens) = match model_answer {
                ModelAnswer::Answered { response_id, answer_text, query_tokens } => {
                    (response_id, answer_text, query_tokens)
                }
                ModelAnswer::Refused { query_tokens } => {
                    remember_answer(&memory_record, &model_query.reason, &Guidance::CannotHelp, None);
                    // A refusal writes nothing: the AI support session keeps the language it asked for.
                    let language = guidance_query.language;
                    return Ok(GuidanceInLanguage { guidance: Guidance::CannotHelp, language, query_tokens });
                }
            };
            response_chain
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .conversation_response_ids
                .record(response_id.clone());
            let parsed_guidance_answer = parse_guidance_answer(
                &answer_text,
                TARGET_CONVENTION,
                (sent_screenshot.width, sent_screenshot.height),
                (screenshot.width, screenshot.height),
            )
            .map_err(RequirementError::new)?;
            response_chain.lock().unwrap_or_else(PoisonError::into_inner).previous_response_id = Some(response_id);
            remember_answer(
                &memory_record,
                &model_query.reason,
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

/// Appends the query, with `remembered_query_text`, and its answer to the
/// memory record, which keeps them only while the memory keeps
/// conversations.
fn remember_exchange(
    memory_record: &MemoryRecord,
    model_query: &ModelQuery,
    remembered_query_text: &str,
    model_answer: &ModelAnswer,
) {
    let answer_text = match model_answer {
        ModelAnswer::Answered { answer_text, .. } => Some(answer_text),
        ModelAnswer::Refused { .. } => None,
    };
    memory_record.append_exchange(
        &model_query.instructions,
        remembered_query_text,
        &model_query.screenshot_jpeg_base64,
        answer_text.map(String::as_str),
    );
}
