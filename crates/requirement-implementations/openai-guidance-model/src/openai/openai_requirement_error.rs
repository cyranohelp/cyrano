use cyrano_ai_support_session::RequirementError;
use serde_json::Value;

/// The AI support session's error for an error answer of OpenAI's API, of HTTP
/// `status` and `body`. The failures that only the user can fix keep their
/// meaning; the others become a message for the developer.
pub(crate) fn openai_requirement_error(status: u16, body: &str) -> RequirementError {
    let error = serde_json::from_str::<Value>(body).unwrap_or_default();
    let code = error["error"]["code"].as_str().unwrap_or_default();
    let param = error["error"]["param"].as_str().unwrap_or_default();
    let message = error["error"]["message"].as_str().unwrap_or_default();
    match (status, code, param) {
        (401, _, _) | (429, "insufficient_quota", _) => RequirementError::ProviderKeyRefused,
        (_, "previous_response_not_found", _) => RequirementError::ConversationExpired,
        // A model refuses a reasoning effort that it does not have, as
        // GPT-6.1 Sol refuses `none`, whatever the code says of the value.
        // A model without reasoning at all refuses the parameter itself, as
        // `unsupported_parameter`: no other effort can fix that.
        (400, code, "reasoning.effort") if code != "unsupported_parameter" => RequirementError::ReasoningLevelRefused,
        _other_error => RequirementError::new(format!("OpenAI answered HTTP {status} ({code}): {message}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unauthorized_answer_is_a_refused_provider_key() {
        // Exercise
        let requirement_error = openai_requirement_error(
            401,
            r#"{"error":{"message":"Incorrect API key provided","type":"invalid_request_error","param":null,"code":"invalid_api_key"}}"#,
        );

        // Verify
        assert_eq!(requirement_error, RequirementError::ProviderKeyRefused);
    }

    #[test]
    fn an_account_without_credit_is_a_refused_provider_key() {
        // Exercise
        let requirement_error = openai_requirement_error(
            429,
            r#"{"error":{"message":"You exceeded your current quota","type":"insufficient_quota","param":null,"code":"insufficient_quota"}}"#,
        );

        // Verify
        assert_eq!(requirement_error, RequirementError::ProviderKeyRefused);
    }

    #[test]
    fn a_response_that_openai_no_longer_keeps_is_an_expired_conversation() {
        // Exercise
        let requirement_error = openai_requirement_error(
            400,
            r#"{"error":{"message":"Previous response not found","type":"invalid_request_error","param":"previous_response_id","code":"previous_response_not_found"}}"#,
        );

        // Verify
        assert_eq!(requirement_error, RequirementError::ConversationExpired);
    }

    #[test]
    fn a_reasoning_effort_that_the_model_does_not_have_is_a_refused_reasoning_level() {
        // Exercise
        let requirement_error = openai_requirement_error(
            400,
            r#"{"error":{"message":"Unsupported value: 'none' is not supported with the 'gpt-6.1-sol' model. Supported values are: 'low', 'medium', and 'high'.","type":"invalid_request_error","param":"reasoning.effort","code":"unsupported_value"}}"#,
        );

        // Verify
        assert_eq!(requirement_error, RequirementError::ReasoningLevelRefused);
    }

    #[test]
    fn a_model_without_reasoning_becomes_a_message_for_the_developer() {
        // Exercise
        let requirement_error = openai_requirement_error(
            400,
            r#"{"error":{"message":"Unsupported parameter: 'reasoning.effort' is not supported with this model.","type":"invalid_request_error","param":"reasoning.effort","code":"unsupported_parameter"}}"#,
        );

        // Verify
        assert_eq!(
            requirement_error,
            RequirementError::new(
                "OpenAI answered HTTP 400 (unsupported_parameter): Unsupported parameter: 'reasoning.effort' is not supported with this model."
            )
        );
    }

    #[test]
    fn another_unsupported_value_becomes_a_message_for_the_developer() {
        // Exercise
        let requirement_error = openai_requirement_error(
            400,
            r#"{"error":{"message":"Unsupported value: 'fast' is not supported with this model.","type":"invalid_request_error","param":"service_tier","code":"unsupported_value"}}"#,
        );

        // Verify
        assert_eq!(
            requirement_error,
            RequirementError::new(
                "OpenAI answered HTTP 400 (unsupported_value): Unsupported value: 'fast' is not supported with this model."
            )
        );
    }

    #[test]
    fn a_rate_limit_becomes_a_message_for_the_developer() {
        // Exercise
        let requirement_error = openai_requirement_error(
            429,
            r#"{"error":{"message":"Rate limit reached","type":"requests","param":null,"code":"rate_limit_exceeded"}}"#,
        );

        // Verify
        assert_eq!(
            requirement_error,
            RequirementError::new("OpenAI answered HTTP 429 (rate_limit_exceeded): Rate limit reached")
        );
    }
}
