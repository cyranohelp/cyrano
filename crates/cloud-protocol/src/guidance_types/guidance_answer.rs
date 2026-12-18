use serde::{Deserialize, Serialize};

/// The guidance model's answer to a [`GuidanceRequest`](crate::GuidanceRequest),
/// tagged by `"kind"`. The server does not check the answer's text: the
/// desktop app parses it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum GuidanceAnswer {
    /// `{"kind": "answered", "response_id": "resp_…", "answer_text": "{…}"}`
    Answered {
        /// Names the response, which the AI support session's next query continues.
        response_id: String,
        /// The answer, as the request's schema shapes it.
        answer_text: String,
    },
    /// The model refused to answer, or its provider's filter stopped it: the
    /// AI support session cannot be helped further. `{"kind": "refused"}`
    Refused,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_reads_from_its_tagged_json() {
        // Setup SUT
        let json = r#"{"kind":"answered","response_id":"resp_1","answer_text":"{\"kind\":\"wait\"}"}"#;

        // Exercise
        let guidance_answer: GuidanceAnswer = serde_json::from_str(json).unwrap();

        // Verify
        assert_eq!(
            guidance_answer,
            GuidanceAnswer::Answered {
                response_id: "resp_1".to_string(),
                answer_text: r#"{"kind":"wait"}"#.to_string()
            }
        );
    }
}
