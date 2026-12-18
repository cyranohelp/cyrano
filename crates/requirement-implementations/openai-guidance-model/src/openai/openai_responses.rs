use std::time::Duration;

use cyrano_ai_support_session::RequirementError;
use serde_json::Value;
use ureq::Agent;

use crate::model_answer::ModelAnswer;
use crate::model_query::ModelQuery;
use crate::openai::openai_requirement_error::openai_requirement_error;
use crate::openai::reasoning_effort::ReasoningEffort;
use crate::openai::responses_request_body::responses_request_body;

/// OpenAI's API, for a provider key of any project.
const OPENAI_API_BASE_URL: &str = "https://api.openai.com/v1";
/// A query waits for the guidance model, which may think a while. This, not
/// the most output tokens of the request, is what limits a long answer in
/// practice.
const TIMEOUT: Duration = Duration::from_secs(120);

/// OpenAI's Responses API, reached directly with the user's provider key.
/// Its calls block: callers make them off the threads that must not wait.
pub struct OpenAiResponses {
    agent: Agent,
    provider_key: String,
    model: String,
    reasoning_effort: ReasoningEffort,
    fast_mode: bool,
}

impl OpenAiResponses {
    /// Guides with `model`, reached with `provider_key`, reasoning with
    /// `reasoning_effort`, in OpenAI's fast mode if `fast_mode`.
    pub fn new(
        provider_key: String,
        model: String,
        reasoning_effort: ReasoningEffort,
        fast_mode: bool,
    ) -> OpenAiResponses {
        let agent = Agent::config_builder().http_status_as_error(false).timeout_global(Some(TIMEOUT)).build().into();
        OpenAiResponses { agent, provider_key, model, reasoning_effort, fast_mode }
    }

    pub(crate) fn answer(&self, model_query: &ModelQuery) -> Result<ModelAnswer, RequirementError> {
        let mut response = self
            .agent
            .post(format!("{OPENAI_API_BASE_URL}/responses"))
            .header("Authorization", &format!("Bearer {}", self.provider_key))
            .send_json(responses_request_body(&self.model, self.reasoning_effort, self.fast_mode, model_query))
            .map_err(|error| RequirementError::new(format!("OpenAI cannot be reached: {error}")))?;
        let status = response.status().as_u16();
        let body = response
            .body_mut()
            .read_to_string()
            .map_err(|error| RequirementError::new(format!("OpenAI's answer cannot be read: {error}")))?;
        if !response.status().is_success() {
            let requirement_error = openai_requirement_error(status, &body);
            // The requirement error says only that the effort was refused:
            // OpenAI's own message, which lists the efforts the model has,
            // is kept for the developer.
            if requirement_error == RequirementError::ReasoningLevelRefused {
                eprintln!("cyrano: OpenAI refused the reasoning effort: {body}");
            }
            return Err(requirement_error);
        }
        let response_value: Value = serde_json::from_str(&body)
            .map_err(|error| RequirementError::new(format!("OpenAI's answer is not JSON: {error}")))?;
        let model_answer = ModelAnswer::of_response(&response_value);
        // OpenAI stores every response, and the conversation deletes only
        // those whose IDs it keeps: a refused or unusable one goes now.
        if !matches!(model_answer, Ok(ModelAnswer::Answered { .. }))
            && let Some(response_id) = response_value["id"].as_str()
            && let Err(failure) = self.delete_response(response_id)
        {
            eprintln!("cyrano: a response without an answer was not deleted: {failure}");
        }
        model_answer.map_err(RequirementError::new)
    }

    /// Deletes a response that OpenAI keeps. One already gone is deleted.
    pub(crate) fn delete_response(&self, response_id: &str) -> Result<(), String> {
        let response = self
            .agent
            .delete(format!("{OPENAI_API_BASE_URL}/responses/{response_id}"))
            .header("Authorization", &format!("Bearer {}", self.provider_key))
            .call()
            .map_err(|error| format!("OpenAI cannot be reached: {error}"))?;
        match response.status().as_u16() {
            200..=299 | 404 => Ok(()),
            status => Err(format!("OpenAI answered HTTP {status}")),
        }
    }
}
