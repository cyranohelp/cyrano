use cyrano_ai_support_session::QueryTokens;
use serde_json::Value;

/// What the guidance model answered to one query, with the tokens it cost
/// where the answer says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ModelAnswer {
    /// The ID of the response, which the next query continues, and the JSON
    /// text of the answer, not yet parsed.
    Answered { response_id: String, answer_text: String, query_tokens: Option<QueryTokens> },
    /// The model refused, or OpenAI's filter stopped it.
    Refused { query_tokens: Option<QueryTokens> },
}

impl ModelAnswer {
    /// Reads a response of the Responses API. Its status comes first: a
    /// refused or cut-short answer may not match the schema.
    pub(crate) fn of_response(response: &Value) -> Result<ModelAnswer, String> {
        let status = response["status"].as_str().unwrap_or_default();
        let query_tokens = query_tokens(response);
        if status == "incomplete" {
            let reason = response["incomplete_details"]["reason"].as_str().unwrap_or("unknown");
            return match reason {
                "content_filter" => Ok(ModelAnswer::Refused { query_tokens }),
                other_reason => Err(format!("the guidance model's answer is incomplete: {other_reason}")),
            };
        }
        if status != "completed" {
            return Err(format!("the guidance model's response is {status:?}: {}", response["error"]));
        }
        let response_id = response["id"].as_str().ok_or("the guidance model's response has no ID")?.to_string();
        let message_contents = response["output"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|output_item| output_item["type"] == "message")
            .flat_map(|message| message["content"].as_array().into_iter().flatten());
        let mut answer_text = String::new();
        for content in message_contents {
            match content["type"].as_str() {
                Some("output_text") => answer_text.push_str(content["text"].as_str().unwrap_or_default()),
                Some("refusal") => return Ok(ModelAnswer::Refused { query_tokens }),
                _other_content => {}
            }
        }
        if answer_text.is_empty() {
            return Err("the guidance model's response has no text".to_string());
        }
        Ok(ModelAnswer::Answered { response_id, answer_text, query_tokens })
    }
}

/// The tokens that a response of the Responses API counts, if it has its
/// usage: its output tokens include the reasoning ones.
fn query_tokens(response: &Value) -> Option<QueryTokens> {
    let usage = &response["usage"];
    Some(QueryTokens {
        input_tokens: usage["input_tokens"].as_u64()?,
        cached_input_tokens: usage["input_tokens_details"]["cached_tokens"].as_u64().unwrap_or(0),
        output_tokens: usage["output_tokens"].as_u64()?,
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_completed_response_gives_its_id_and_its_text() {
        // Setup SUT
        let response = json!({
            "id": "resp_1",
            "status": "completed",
            "output": [
                { "type": "reasoning", "summary": [] },
                { "type": "message", "role": "assistant", "content": [
                    { "type": "output_text", "text": "{\"kind\":\"wait\"}", "annotations": [] }
                ] }
            ]
        });

        // Exercise
        let model_answer = ModelAnswer::of_response(&response);

        // Verify
        assert_eq!(
            model_answer,
            Ok(ModelAnswer::Answered {
                response_id: "resp_1".to_string(),
                answer_text: r#"{"kind":"wait"}"#.to_string(),
                query_tokens: None
            })
        );
    }

    #[test]
    fn a_response_with_its_usage_gives_the_tokens_it_cost() {
        // Setup SUT
        let response = json!({
            "id": "resp_1",
            "status": "completed",
            "output": [{ "type": "message", "role": "assistant", "content": [
                { "type": "output_text", "text": "{\"kind\":\"wait\"}", "annotations": [] }
            ] }],
            "usage": {
                "input_tokens": 2400,
                "input_tokens_details": { "cached_tokens": 1800 },
                "output_tokens": 350,
                "output_tokens_details": { "reasoning_tokens": 200 },
                "total_tokens": 2750
            }
        });

        // Exercise
        let model_answer = ModelAnswer::of_response(&response);

        // Verify
        assert_eq!(
            model_answer.map(|model_answer| match model_answer {
                ModelAnswer::Answered { query_tokens, .. } | ModelAnswer::Refused { query_tokens } => query_tokens,
            }),
            Ok(Some(QueryTokens { input_tokens: 2400, cached_input_tokens: 1800, output_tokens: 350 }))
        );
    }

    #[test]
    fn a_refusal_is_refused() {
        // Setup SUT
        let response = json!({
            "id": "resp_1",
            "status": "completed",
            "output": [{ "type": "message", "role": "assistant", "content": [
                { "type": "refusal", "refusal": "I can't help with that." }
            ] }]
        });

        // Exercise and verify
        assert_eq!(ModelAnswer::of_response(&response), Ok(ModelAnswer::Refused { query_tokens: None }));
    }

    #[test]
    fn a_response_stopped_by_the_filter_is_refused() {
        // Setup SUT
        let response = json!({
            "id": "resp_1",
            "status": "incomplete",
            "incomplete_details": { "reason": "content_filter" },
            "output": []
        });

        // Exercise and verify
        assert_eq!(ModelAnswer::of_response(&response), Ok(ModelAnswer::Refused { query_tokens: None }));
    }

    #[test]
    fn a_response_cut_at_the_most_tokens_is_an_error() {
        // Setup SUT
        let response = json!({
            "id": "resp_1",
            "status": "incomplete",
            "incomplete_details": { "reason": "max_output_tokens" },
            "output": []
        });

        // Exercise and verify
        assert!(ModelAnswer::of_response(&response).is_err());
    }
}
