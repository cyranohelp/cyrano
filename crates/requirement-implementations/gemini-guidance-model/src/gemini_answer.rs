use cyrano_ai_support_session::QueryTokens;
use serde_json::Value;

/// What Gemini answered to one query, with the tokens it cost where the
/// answer says.
#[derive(Debug, PartialEq)]
pub(crate) enum GeminiAnswer {
    /// The model's turn, which the next query sends back with its thought
    /// signatures, and the JSON text of the answer, not yet parsed.
    Answered { model_content: Value, answer_text: String, query_tokens: Option<QueryTokens> },
    /// A safety filter stopped the query or the answer.
    Refused { query_tokens: Option<QueryTokens> },
}

impl GeminiAnswer {
    /// Reads a response of `generateContent`. Its finish reason comes first:
    /// a refused or cut-short answer may not match the schema.
    pub(crate) fn of_response(response: &Value) -> Result<GeminiAnswer, String> {
        let query_tokens = query_tokens(response);
        if response["promptFeedback"]["blockReason"].is_string() {
            return Ok(GeminiAnswer::Refused { query_tokens });
        }
        let candidate = &response["candidates"][0];
        match candidate["finishReason"].as_str().unwrap_or_default() {
            "STOP" => {}
            "SAFETY" | "PROHIBITED_CONTENT" | "BLOCKLIST" | "SPII" | "IMAGE_SAFETY" => {
                return Ok(GeminiAnswer::Refused { query_tokens });
            }
            other_reason => return Err(format!("the guidance model's answer ended with {other_reason:?}")),
        }
        // The thoughts are summaries, which the model's turn keeps but the
        // answer leaves out.
        let answer_text: String = candidate["content"]["parts"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|part| part["thought"] != true)
            .filter_map(|part| part["text"].as_str())
            .collect();
        if answer_text.is_empty() {
            return Err("the guidance model's answer has no text".to_string());
        }
        Ok(GeminiAnswer::Answered { model_content: candidate["content"].clone(), answer_text, query_tokens })
    }
}

/// The tokens that a response of `generateContent` counts, if it has its
/// usage metadata: Gemini bills the thoughts as output.
fn query_tokens(response: &Value) -> Option<QueryTokens> {
    let usage_metadata = &response["usageMetadata"];
    Some(QueryTokens {
        input_tokens: usage_metadata["promptTokenCount"].as_u64()?,
        cached_input_tokens: usage_metadata["cachedContentTokenCount"].as_u64().unwrap_or(0),
        output_tokens: usage_metadata["candidatesTokenCount"].as_u64().unwrap_or(0)
            + usage_metadata["thoughtsTokenCount"].as_u64().unwrap_or(0),
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_finished_answer_gives_the_model_turn_and_its_text_without_the_thoughts() {
        // Setup SUT
        let response = json!({ "candidates": [{
            "finishReason": "STOP",
            "content": { "role": "model", "parts": [
                { "text": "Looking for the menu.", "thought": true },
                { "text": "{\"kind\":\"wait\"}", "thoughtSignature": "c2lnbmF0dXJl" }
            ] }
        }] });

        // Exercise
        let gemini_answer = GeminiAnswer::of_response(&response);

        // Verify
        assert_eq!(
            gemini_answer,
            Ok(GeminiAnswer::Answered {
                model_content: json!({ "role": "model", "parts": [
                    { "text": "Looking for the menu.", "thought": true },
                    { "text": "{\"kind\":\"wait\"}", "thoughtSignature": "c2lnbmF0dXJl" }
                ] }),
                answer_text: r#"{"kind":"wait"}"#.to_string(),
                query_tokens: None
            })
        );
    }

    #[test]
    fn an_answer_with_its_usage_metadata_gives_the_tokens_it_cost_with_the_thoughts_as_output() {
        // Setup SUT
        let response = json!({
            "candidates": [{
                "finishReason": "STOP",
                "content": { "role": "model", "parts": [{ "text": "{\"kind\":\"wait\"}" }] }
            }],
            "usageMetadata": {
                "promptTokenCount": 2400,
                "cachedContentTokenCount": 1800,
                "candidatesTokenCount": 150,
                "thoughtsTokenCount": 200,
                "totalTokenCount": 2750
            }
        });

        // Exercise
        let gemini_answer = GeminiAnswer::of_response(&response);

        // Verify
        assert_eq!(
            gemini_answer.map(|gemini_answer| match gemini_answer {
                GeminiAnswer::Answered { query_tokens, .. } | GeminiAnswer::Refused { query_tokens } => query_tokens,
            }),
            Ok(Some(QueryTokens { input_tokens: 2400, cached_input_tokens: 1800, output_tokens: 350 }))
        );
    }

    #[test]
    fn a_blocked_query_is_refused() {
        // Setup SUT
        let response = json!({ "promptFeedback": { "blockReason": "SAFETY" } });

        // Exercise and verify
        assert_eq!(GeminiAnswer::of_response(&response), Ok(GeminiAnswer::Refused { query_tokens: None }));
    }

    #[test]
    fn an_answer_stopped_for_safety_is_refused() {
        // Setup SUT
        let response = json!({ "candidates": [{ "finishReason": "SAFETY", "content": { "parts": [] } }] });

        // Exercise and verify
        assert_eq!(GeminiAnswer::of_response(&response), Ok(GeminiAnswer::Refused { query_tokens: None }));
    }

    #[test]
    fn an_answer_cut_at_the_most_tokens_is_an_error() {
        // Setup SUT
        let response = json!({ "candidates": [{ "finishReason": "MAX_TOKENS", "content": { "parts": [] } }] });

        // Exercise and verify
        assert!(GeminiAnswer::of_response(&response).is_err());
    }
}
