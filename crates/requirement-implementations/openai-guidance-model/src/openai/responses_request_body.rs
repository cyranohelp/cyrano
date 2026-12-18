use serde_json::{Value, json};

use crate::model_query::ModelQuery;
use crate::openai::reasoning_effort::ReasoningEffort;

/// The most tokens of an answer, reasoning included. It only stops a runaway
/// answer, which it cuts as an incomplete one: each reasoning effort fits,
/// the high one too, as OpenAI's reasoning guide says to reserve at least
/// 25,000 tokens for reasoning and the answer, and this leaves more than
/// twice that. In practice the request's timeout of 120 seconds limits a
/// long answer, well before it writes this many tokens. It stays below the
/// 128,000 tokens that the default guidance model, GPT-6.1 Terra, writes at
/// most. The limit costs nothing in itself: only the tokens written are paid.
const MAXIMUM_OUTPUT_TOKENS: u32 = 64_000;

/// The Responses API's request for one query to `model`, reasoning with
/// `reasoning_effort`, in fast mode if `fast_mode`. OpenAI keeps the
/// response, which the next query continues by its ID, until the
/// conversation's end deletes it.
pub(crate) fn responses_request_body(
    model: &str,
    reasoning_effort: ReasoningEffort,
    fast_mode: bool,
    model_query: &ModelQuery,
) -> Value {
    let mut request_body = json!({
        "model": model,
        "instructions": model_query.instructions,
        "previous_response_id": model_query.previous_response_id,
        "store": true,
        "reasoning": { "effort": reasoning_effort.wire_value() },
        "max_output_tokens": MAXIMUM_OUTPUT_TOKENS,
        "text": {
            "format": {
                "type": "json_schema",
                "name": "guidance",
                "schema": model_query.answer_schema,
                "strict": true
            }
        },
        "input": [{
            "role": "user",
            "content": [
                {
                    "type": "input_image",
                    "image_url": format!("data:image/jpeg;base64,{}", model_query.screenshot_jpeg_base64)
                },
                { "type": "input_text", "text": model_query.query_text }
            ]
        }]
    });
    // Without it, the request takes the project's service tier, as it always
    // did: standard, unless the project chose another.
    if fast_mode {
        request_body["service_tier"] = json!("fast");
    }
    request_body
}

#[cfg(test)]
mod tests {
    use cyrano_ai_support_session::{Language, QueryReason};

    use super::*;

    #[test]
    fn fast_mode_asks_for_the_fast_service_tier() {
        // Exercise
        let model_query = ModelQuery {
            language: Language::English,
            reason: QueryReason::WaitOver,
            instructions: "Guide the user.".to_string(),
            answer_schema: json!({}),
            previous_response_id: None,
            screenshot_jpeg_base64: String::new(),
            query_text: "The wait is over.".to_string(),
        };
        let request_body = responses_request_body("gpt-6.1-terra", ReasoningEffort::Low, true, &model_query);

        // Verify
        assert_eq!(request_body["service_tier"], json!("fast"));
    }

    #[test]
    fn without_fast_mode_the_request_names_no_service_tier() {
        // Exercise
        let model_query = ModelQuery {
            language: Language::English,
            reason: QueryReason::WaitOver,
            instructions: "Guide the user.".to_string(),
            answer_schema: json!({}),
            previous_response_id: None,
            screenshot_jpeg_base64: String::new(),
            query_text: "The wait is over.".to_string(),
        };
        let request_body = responses_request_body("gpt-6.1-terra", ReasoningEffort::Low, false, &model_query);

        // Verify
        assert!(request_body.get("service_tier").is_none());
    }
}
