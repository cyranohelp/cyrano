use serde::{Deserialize, Serialize};

use crate::ErrorCode;

/// The body of every failed request: `{"error": "no_plan"}`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct ErrorAnswer {
    pub error: ErrorCode,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_answer_names_its_code_in_snake_case() {
        // Setup SUT
        let error_answer = ErrorAnswer { error: ErrorCode::AllowanceExhausted };

        // Exercise
        let json = serde_json::to_string(&error_answer).unwrap();

        // Verify
        assert_eq!(json, r#"{"error":"allowance_exhausted"}"#);
    }
}
