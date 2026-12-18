use cyrano_ai_support_session::RequirementError;
use serde_json::Value;

use crate::thinking_level::ThinkingLevel;

/// The AI support session's error for an error answer of Gemini's API, of HTTP
/// `status` and `body`, to a request that thought at `thinking_level`. The
/// failures that only the user can fix keep their meaning; the others become a
/// message for the developer.
pub(crate) fn gemini_requirement_error(status: u16, body: &str, thinking_level: ThinkingLevel) -> RequirementError {
    let error = serde_json::from_str::<Value>(body).unwrap_or_default();
    let message = error["error"]["message"].as_str().unwrap_or_default();
    let error_status = error["error"]["status"].as_str().unwrap_or_default();
    let reasons: Vec<&str> = error["error"]["details"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|detail| detail["reason"].as_str())
        .collect();
    match status {
        // A wrong or revoked key, or an account without credit left.
        401..=403 => RequirementError::ProviderKeyRefused,
        400 if reasons.contains(&"API_KEY_INVALID") => RequirementError::ProviderKeyRefused,
        400 if error_status == "INVALID_ARGUMENT" && refuses_the_thinking_level(message, thinking_level) => {
            RequirementError::ReasoningLevelRefused
        }
        _other_status => RequirementError::new(format!("Gemini answered HTTP {status}: {message}")),
    }
}

/// Whether the message of an invalid argument refuses `thinking_level`, as
/// "Thinking level LOW is not supported for this model.": Gemini says which
/// argument only in the message. A model without thinking levels at all
/// answers "Thinking level is not supported for this model.", naming no
/// level: another level cannot fix that, so it is not a refused level.
fn refuses_the_thinking_level(message: &str, thinking_level: ThinkingLevel) -> bool {
    let letters: String =
        message.chars().filter(char::is_ascii_alphabetic).map(|character| character.to_ascii_lowercase()).collect();
    letters.contains("thinkinglevel")
        && message
            .split(|character: char| !character.is_ascii_alphanumeric())
            .any(|word| word == thinking_level.wire_value())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_invalid_key_is_a_refused_provider_key() {
        // Exercise
        let requirement_error = gemini_requirement_error(
            400,
            r#"{"error":{"code":400,"message":"API key not valid. Please pass a valid API key.","status":"INVALID_ARGUMENT",
                "details":[{"@type":"type.googleapis.com/google.rpc.ErrorInfo","reason":"API_KEY_INVALID",
                "domain":"googleapis.com"}]}}"#,
            ThinkingLevel::Low,
        );

        // Verify
        assert_eq!(requirement_error, RequirementError::ProviderKeyRefused);
    }

    #[test]
    fn an_account_without_credit_is_a_refused_provider_key() {
        // Exercise
        let requirement_error = gemini_requirement_error(
            402,
            r#"{"error":{"code":402,"message":"Your prepayment credits are depleted.","status":"FAILED_PRECONDITION"}}"#,
            ThinkingLevel::Low,
        );

        // Verify
        assert_eq!(requirement_error, RequirementError::ProviderKeyRefused);
    }

    #[test]
    fn a_thinking_level_that_the_model_does_not_have_is_a_refused_reasoning_level() {
        // Exercise
        let requirement_error = gemini_requirement_error(
            400,
            r#"{"error":{"code":400,"message":"Thinking level LOW is not supported for this model. Please retry with other thinking level.","status":"INVALID_ARGUMENT"}}"#,
            ThinkingLevel::Low,
        );

        // Verify
        assert_eq!(requirement_error, RequirementError::ReasoningLevelRefused);
    }

    #[test]
    fn a_model_without_thinking_levels_becomes_a_message_for_the_developer() {
        // Exercise
        let requirement_error = gemini_requirement_error(
            400,
            r#"{"error":{"code":400,"message":"Thinking level is not supported for this model.","status":"INVALID_ARGUMENT"}}"#,
            ThinkingLevel::Low,
        );

        // Verify
        assert_eq!(
            requirement_error,
            RequirementError::new("Gemini answered HTTP 400: Thinking level is not supported for this model.")
        );
    }

    #[test]
    fn another_invalid_argument_becomes_a_message_for_the_developer() {
        // Exercise
        let requirement_error = gemini_requirement_error(
            400,
            r#"{"error":{"code":400,"message":"Request contains an invalid argument.","status":"INVALID_ARGUMENT"}}"#,
            ThinkingLevel::Low,
        );

        // Verify
        assert_eq!(
            requirement_error,
            RequirementError::new("Gemini answered HTTP 400: Request contains an invalid argument.")
        );
    }

    #[test]
    fn an_unknown_model_becomes_a_message_for_the_developer() {
        // Exercise
        let requirement_error = gemini_requirement_error(
            404,
            r#"{"error":{"code":404,"message":"models/gemini-9 is not found for API version v1beta.","status":"NOT_FOUND"}}"#,
            ThinkingLevel::Low,
        );

        // Verify
        assert_eq!(
            requirement_error,
            RequirementError::new("Gemini answered HTTP 404: models/gemini-9 is not found for API version v1beta.")
        );
    }
}
