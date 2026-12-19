use cyrano_ai_support_session::RequirementError;
use cyrano_cloud_client::{CloudClient, EndConversationRequest, GuidanceAnswer, GuidanceRequest};

use crate::cyrano::cloud_requirement_error::cloud_requirement_error;
use crate::cyrano::wire_language::wire_language;
use crate::cyrano::wire_query_reason::wire_query_reason;
use crate::model_answer::ModelAnswer;
use crate::model_query::ModelQuery;

/// Sends a query to Cyrano's server, which forwards it to OpenAI with
/// Cyrano's key.
pub(crate) fn cyrano_guidance(
    cloud_client: &CloudClient,
    model_query: &ModelQuery,
) -> Result<ModelAnswer, RequirementError> {
    let guidance_request = GuidanceRequest {
        language: wire_language(model_query.language),
        reason: wire_query_reason(&model_query.reason),
        instructions: model_query.instructions.clone(),
        answer_schema: model_query.answer_schema.clone(),
        previous_response_id: model_query.previous_response_id.clone(),
        screenshot_jpeg_base64: model_query.screenshot_jpeg_base64.clone(),
        query_text: model_query.query_text.clone(),
    };
    // Cyrano's server does not pass on the tokens that OpenAI counted.
    match cloud_client.guidance(&guidance_request).map_err(cloud_requirement_error)? {
        GuidanceAnswer::Answered { response_id, answer_text } => {
            Ok(ModelAnswer::Answered { response_id, answer_text, query_tokens: None })
        }
        GuidanceAnswer::Refused => Ok(ModelAnswer::Refused { query_tokens: None }),
    }
}

/// Asks Cyrano's server to delete the responses that OpenAI keeps, as many
/// at a time as it takes.
pub(crate) fn end_cyrano_conversation(cloud_client: &CloudClient, response_ids: &[String]) -> Result<(), String> {
    for response_ids in response_ids.chunks(EndConversationRequest::MAXIMUM_RESPONSES) {
        cloud_client
            .end_conversation(&EndConversationRequest { response_ids: response_ids.to_vec() })
            .map_err(|cloud_error| cloud_error.to_string())?;
    }
    Ok(())
}
