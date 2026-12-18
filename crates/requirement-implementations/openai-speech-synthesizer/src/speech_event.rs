use serde_json::Value;

use crate::response_usage::ResponseUsage;

/// An event of the Realtime API's session that the speech stream acts on.
/// Nothing in it is trusted yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SpeechEvent {
    /// The answer has started: its ID, which a cancel names.
    ResponseCreated { response_id: String },
    /// More of the answer's audio, in base64.
    AudioDelta { audio_base64: String },
    /// The answer is over, completed or not, with the tokens it used.
    ResponseDone { response_usage: ResponseUsage },
    /// The session failed: its error's code and message.
    Error { code: String, message: String },
    /// Any other event, such as the session's creation or the answer's
    /// transcript.
    Other,
}

impl SpeechEvent {
    pub(crate) fn parse(text: &str) -> Result<SpeechEvent, String> {
        let event: Value =
            serde_json::from_str(text).map_err(|error| format!("OpenAI sent an event that is not JSON: {error}"))?;
        Ok(match event["type"].as_str().unwrap_or_default() {
            "response.created" => SpeechEvent::ResponseCreated {
                response_id: event["response"]["id"].as_str().unwrap_or_default().to_string(),
            },
            "response.output_audio.delta" => {
                SpeechEvent::AudioDelta { audio_base64: event["delta"].as_str().unwrap_or_default().to_string() }
            }
            "response.done" => {
                let usage = &event["response"]["usage"];
                let tokens = |value: &Value| value.as_u64().and_then(|tokens| u32::try_from(tokens).ok()).unwrap_or(0);
                SpeechEvent::ResponseDone {
                    response_usage: ResponseUsage {
                        input_tokens: tokens(&usage["input_tokens"]),
                        output_text_tokens: tokens(&usage["output_token_details"]["text_tokens"]),
                        output_audio_tokens: tokens(&usage["output_token_details"]["audio_tokens"]),
                    },
                }
            }
            "error" => SpeechEvent::Error {
                code: event["error"]["code"].as_str().unwrap_or_default().to_string(),
                message: event["error"]["message"].as_str().unwrap_or("no message").to_string(),
            },
            _other_type => SpeechEvent::Other,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_created_response_gives_its_id() {
        // Exercise
        let speech_event = SpeechEvent::parse(
            r#"{"type":"response.created","event_id":"event_1","response":{"object":"realtime.response","id":"resp_1","status":"in_progress"}}"#,
        );

        // Verify
        assert_eq!(speech_event, Ok(SpeechEvent::ResponseCreated { response_id: "resp_1".to_string() }));
    }

    #[test]
    fn an_audio_delta_gives_its_audio() {
        // Exercise
        let speech_event = SpeechEvent::parse(
            r#"{"type":"response.output_audio.delta","event_id":"event_1","response_id":"resp_1","item_id":"item_1","output_index":0,"content_index":0,"delta":"AAAAAA=="}"#,
        );

        // Verify
        assert_eq!(speech_event, Ok(SpeechEvent::AudioDelta { audio_base64: "AAAAAA==".to_string() }));
    }

    #[test]
    fn a_done_response_gives_its_input_and_its_text_and_audio_output() {
        // Exercise
        let speech_event = SpeechEvent::parse(
            r#"{"type":"response.done","response":{"status":"completed","usage":{"total_tokens":112,"input_tokens":36,"output_tokens":76,"input_token_details":{"text_tokens":36,"audio_tokens":0},"output_token_details":{"text_tokens":44,"audio_tokens":32,"reasoning_tokens":26}}}}"#,
        );

        // Verify
        assert_eq!(
            speech_event,
            Ok(SpeechEvent::ResponseDone {
                response_usage: ResponseUsage { input_tokens: 36, output_text_tokens: 44, output_audio_tokens: 32 }
            })
        );
    }

    #[test]
    fn a_done_response_without_usage_used_no_tokens() {
        // Exercise
        let speech_event = SpeechEvent::parse(r#"{"type":"response.done","response":{"status":"failed"}}"#);

        // Verify
        assert_eq!(speech_event, Ok(SpeechEvent::ResponseDone { response_usage: ResponseUsage::default() }));
    }

    #[test]
    fn an_error_gives_its_code_and_its_message() {
        // Exercise
        let speech_event = SpeechEvent::parse(
            r#"{"type":"error","event_id":"event_2","error":{"type":"invalid_request_error","code":"insufficient_quota","message":"You exceeded your current quota"}}"#,
        );

        // Verify
        assert_eq!(
            speech_event,
            Ok(SpeechEvent::Error {
                code: "insufficient_quota".to_string(),
                message: "You exceeded your current quota".to_string()
            })
        );
    }
}
