use serde_json::Value;

/// An event of the Realtime API's transcription session that the stream
/// acts on. Nothing in it is trusted yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RealtimeEvent {
    /// More words of an item's transcript, while the user speaks.
    Delta { item_id: String, delta: String },
    /// An item's whole transcript, which replaces its deltas.
    Completed { item_id: String, transcript: String },
    /// The committed audio became an item.
    Committed { item_id: String },
    /// An item's transcription failed.
    Failed { message: String },
    /// The session failed: its error's code and message.
    Error { code: String, message: String },
    /// Any other event, such as the session's creation.
    Other,
}

impl RealtimeEvent {
    pub(crate) fn parse(text: &str) -> Result<RealtimeEvent, String> {
        let event: Value =
            serde_json::from_str(text).map_err(|error| format!("OpenAI sent an event that is not JSON: {error}"))?;
        let field = |name: &str| event[name].as_str().unwrap_or_default().to_string();
        Ok(match event["type"].as_str().unwrap_or_default() {
            "conversation.item.input_audio_transcription.delta" => {
                RealtimeEvent::Delta { item_id: field("item_id"), delta: field("delta") }
            }
            "conversation.item.input_audio_transcription.completed" => {
                RealtimeEvent::Completed { item_id: field("item_id"), transcript: field("transcript") }
            }
            "input_audio_buffer.committed" => RealtimeEvent::Committed { item_id: field("item_id") },
            "conversation.item.input_audio_transcription.failed" => RealtimeEvent::Failed {
                message: event["error"]["message"].as_str().unwrap_or("no message").to_string(),
            },
            "error" => RealtimeEvent::Error {
                code: event["error"]["code"].as_str().unwrap_or_default().to_string(),
                message: event["error"]["message"].as_str().unwrap_or("no message").to_string(),
            },
            _other_type => RealtimeEvent::Other,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_delta_gives_its_item_and_its_words() {
        // Exercise
        let realtime_event = RealtimeEvent::parse(
            r#"{"type":"conversation.item.input_audio_transcription.delta","event_id":"event_1","item_id":"item_1","content_index":0,"delta":"Voglio"}"#,
        );

        // Verify
        assert_eq!(
            realtime_event,
            Ok(RealtimeEvent::Delta { item_id: "item_1".to_string(), delta: "Voglio".to_string() })
        );
    }

    #[test]
    fn an_error_gives_its_code_and_its_message() {
        // Exercise
        let realtime_event = RealtimeEvent::parse(
            r#"{"type":"error","event_id":"event_2","error":{"type":"invalid_request_error","code":"insufficient_quota","message":"You exceeded your current quota"}}"#,
        );

        // Verify
        assert_eq!(
            realtime_event,
            Ok(RealtimeEvent::Error {
                code: "insufficient_quota".to_string(),
                message: "You exceeded your current quota".to_string()
            })
        );
    }

    #[test]
    fn an_event_that_is_not_json_is_an_error() {
        // Exercise and verify
        assert!(RealtimeEvent::parse("Voglio").is_err());
    }
}
