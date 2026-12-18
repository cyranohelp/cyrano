use cyrano_cloud_protocol::{ErrorAnswer, ErrorCode};
use serde::de::DeserializeOwned;
use ureq::Body;
use ureq::http::Response;

use crate::CloudError;

/// The answer of an API route: its JSON on success, else the error that its
/// [`ErrorAnswer`] names. The server's answer is parsed here, once.
pub(crate) fn api_answer<Answer: DeserializeOwned>(mut response: Response<Body>) -> Result<Answer, CloudError> {
    let status = response.status();
    if status.is_success() {
        return response
            .body_mut()
            .read_json::<Answer>()
            .map_err(|error| CloudError::Other(format!("the server's answer is not as expected: {error}")));
    }
    Err(api_error(status.as_u16(), &response.body_mut().read_to_string().unwrap_or_default()))
}

/// Whether a route that answers no body succeeded.
pub(crate) fn empty_api_answer(mut response: Response<Body>) -> Result<(), CloudError> {
    let status = response.status();
    if status.is_success() {
        return Ok(());
    }
    Err(api_error(status.as_u16(), &response.body_mut().read_to_string().unwrap_or_default()))
}

fn api_error(status: u16, body: &str) -> CloudError {
    let Ok(error_answer) = serde_json::from_str::<ErrorAnswer>(body) else {
        return CloudError::Other(format!("the server answered HTTP {status}"));
    };
    match error_answer.error {
        ErrorCode::Unauthorized => CloudError::SignedOut,
        ErrorCode::NoPlan => CloudError::NoPlan,
        ErrorCode::AllowanceExhausted => CloudError::AllowanceExhausted,
        ErrorCode::NotFound => CloudError::NotFound,
        ErrorCode::ConversationExpired => CloudError::ConversationExpired,
        ErrorCode::DesktopAppOutdated => CloudError::DesktopAppOutdated,
        ErrorCode::InvalidRequest => CloudError::Other("the server found the request invalid".to_string()),
        ErrorCode::ProviderFailed => CloudError::Other("a service behind the server failed".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_allowance_exhausted_error_answer_is_its_cloud_error() {
        // Exercise
        let cloud_error = api_error(402, r#"{"error":"allowance_exhausted"}"#);

        // Verify
        assert_eq!(cloud_error, CloudError::AllowanceExhausted);
    }

    #[test]
    fn a_no_plan_error_answer_is_its_cloud_error() {
        // Exercise
        let cloud_error = api_error(402, r#"{"error":"no_plan"}"#);

        // Verify
        assert_eq!(cloud_error, CloudError::NoPlan);
    }

    #[test]
    fn a_conversation_expired_error_answer_is_its_cloud_error() {
        // Exercise
        let cloud_error = api_error(410, r#"{"error":"conversation_expired"}"#);

        // Verify
        assert_eq!(cloud_error, CloudError::ConversationExpired);
    }

    #[test]
    fn an_unauthorized_error_answer_means_signed_out() {
        // Exercise
        let cloud_error = api_error(401, r#"{"error":"unauthorized"}"#);

        // Verify
        assert_eq!(cloud_error, CloudError::SignedOut);
    }

    #[test]
    fn a_desktop_app_outdated_error_answer_is_its_cloud_error() {
        // Exercise
        let cloud_error = api_error(426, r#"{"error":"desktop_app_outdated"}"#);

        // Verify
        assert_eq!(cloud_error, CloudError::DesktopAppOutdated);
    }

    /// How a released desktop app reads a code that the server added after its
    /// release.
    #[test]
    fn an_error_code_that_the_desktop_app_does_not_know_is_another_error_with_the_status() {
        // Exercise
        let cloud_error = api_error(410, r#"{"error":"a_code_added_after_this_desktop_app"}"#);

        // Verify
        assert_eq!(cloud_error, CloudError::Other("the server answered HTTP 410".to_string()));
    }

    #[test]
    fn a_body_that_is_not_an_error_answer_is_another_error_with_the_status() {
        // Exercise
        let cloud_error = api_error(503, "<html>Service Unavailable</html>");

        // Verify
        assert_eq!(cloud_error, CloudError::Other("the server answered HTTP 503".to_string()));
    }
}
