use std::time::Duration;

use cyrano_ai_support_session::RequirementError;
use serde_json::Value;
use ureq::Agent;

use crate::gemini_requirement_error::gemini_requirement_error;
use crate::thinking_level::ThinkingLevel;

/// Gemini's API, for a provider key of any project.
const GEMINI_API_BASE_URL: &str = "https://generativelanguage.googleapis.com/v1beta";

/// A query waits for the guidance model, which may think a while. This, not
/// the most output tokens of the request, is what limits a long answer in
/// practice.
const TIMEOUT: Duration = Duration::from_secs(120);

/// Gemini's `generateContent`, reached with the user's provider key, which
/// keeps nothing of what it is sent. Its calls block: callers make them off
/// the threads that must not wait.
pub(crate) struct GeminiGenerateContent {
    agent: Agent,
    provider_key: String,
    model: String,
    /// What every request of the model asks for.
    pub(crate) thinking_level: ThinkingLevel,
    pub(crate) priority_inference: bool,
}

impl GeminiGenerateContent {
    pub(crate) fn new(
        provider_key: String,
        model: String,
        thinking_level: ThinkingLevel,
        priority_inference: bool,
    ) -> GeminiGenerateContent {
        let agent = Agent::config_builder().http_status_as_error(false).timeout_global(Some(TIMEOUT)).build().into();
        GeminiGenerateContent { agent, provider_key, model, thinking_level, priority_inference }
    }

    /// The response to `request_body`, as JSON not yet read.
    pub(crate) fn generate(&self, request_body: &Value) -> Result<Value, RequirementError> {
        let mut response = self
            .agent
            .post(format!("{GEMINI_API_BASE_URL}/models/{}:generateContent", self.model))
            .header("x-goog-api-key", &self.provider_key)
            .send_json(request_body)
            .map_err(|error| RequirementError::new(format!("Gemini cannot be reached: {error}")))?;
        let status = response.status().as_u16();
        let body = response
            .body_mut()
            .read_to_string()
            .map_err(|error| RequirementError::new(format!("Gemini's answer cannot be read: {error}")))?;
        if !response.status().is_success() {
            let requirement_error = gemini_requirement_error(status, &body, self.thinking_level);
            // The requirement error says only that the level was refused:
            // Gemini's own message is kept for the developer.
            if requirement_error == RequirementError::ReasoningLevelRefused {
                eprintln!("cyrano: Gemini refused the thinking level: {body}");
            }
            return Err(requirement_error);
        }
        serde_json::from_str(&body)
            .map_err(|error| RequirementError::new(format!("Gemini's answer is not JSON: {error}")))
    }
}
