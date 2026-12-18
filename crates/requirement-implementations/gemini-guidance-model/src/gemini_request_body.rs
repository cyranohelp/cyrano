use serde_json::{Value, json};

use crate::thinking_level::ThinkingLevel;

/// The most tokens of an answer, thinking included. It only stops a runaway
/// answer, which it cuts as an incomplete one: each thinking level fits, the
/// high one too, as this is nearly the 65,536 tokens that the default
/// guidance model, Gemini 4 Hydrogen, writes at most in a request that is
/// not a long decode. In practice the request's timeout of 120 seconds
/// limits a long answer, well before it writes this many tokens. The limit
/// costs nothing in itself: only the tokens written are paid.
const MAXIMUM_OUTPUT_TOKENS: u32 = 64_000;

/// The request of `generateContent` with `instructions`, whose answer
/// follows `answer_schema`, for the conversation's `contents`, the last of
/// which is the query's own turn, thinking at `thinking_level`, with
/// priority inference if `priority_inference`.
pub(crate) fn gemini_request_body(
    instructions: &str,
    answer_schema: &Value,
    contents: &[Value],
    thinking_level: ThinkingLevel,
    priority_inference: bool,
) -> Value {
    let mut request_body = json!({
        "systemInstruction": { "parts": [{ "text": instructions }] },
        "contents": contents,
        "generationConfig": {
            "responseMimeType": "application/json",
            "responseJsonSchema": answer_schema,
            "maxOutputTokens": MAXIMUM_OUTPUT_TOKENS,
            "thinkingConfig": { "thinkingLevel": thinking_level.wire_value() }
        }
    });
    // Without it, the request takes the standard tier, as it always did.
    if priority_inference {
        request_body["service_tier"] = json!("priority");
    }
    request_body
}

/// The user's turn of one query: the screenshot sent, then the query's text.
pub(crate) fn gemini_user_content(screenshot_jpeg_base64: &str, query_text: &str) -> Value {
    json!({
        "role": "user",
        "parts": [
            { "inlineData": { "mimeType": "image/jpeg", "data": screenshot_jpeg_base64 } },
            { "text": query_text }
        ]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn priority_inference_asks_for_the_priority_service_tier() {
        // Exercise
        let request_body =
            gemini_request_body("Guide the user.", &json!({}), &[json!({ "role": "user" })], ThinkingLevel::Low, true);

        // Verify
        assert_eq!(request_body["service_tier"], json!("priority"));
    }

    #[test]
    fn without_priority_inference_the_request_names_no_service_tier() {
        // Exercise
        let request_body =
            gemini_request_body("Guide the user.", &json!({}), &[json!({ "role": "user" })], ThinkingLevel::Low, false);

        // Verify
        assert!(request_body.get("service_tier").is_none());
    }
}
