use serde_json::Value;

/// A server message of the Live API's session that the speech stream acts
/// on.
/// Nothing in it is trusted yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum LiveMessage {
    /// The session is ready for the text.
    SetupComplete,
    /// More of the answer's audio, in base64, one entry per part.
    Audio { audio_base64: Vec<String> },
    /// The answer is over.
    TurnComplete,
    /// Any other message, such as the usage or the answer's transcript.
    Other,
}

impl LiveMessage {
    pub(crate) fn parse(text: &str) -> Result<LiveMessage, String> {
        let message: Value =
            serde_json::from_str(text).map_err(|error| format!("Gemini sent a message that is not JSON: {error}"))?;
        if message.get("setupComplete").is_some() {
            return Ok(LiveMessage::SetupComplete);
        }
        let server_content = &message["serverContent"];
        if server_content["turnComplete"].as_bool() == Some(true) {
            return Ok(LiveMessage::TurnComplete);
        }
        let audio_base64: Vec<String> = server_content["modelTurn"]["parts"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|part| part["inlineData"]["data"].as_str())
            .map(str::to_string)
            .collect();
        if audio_base64.is_empty() {
            return Ok(LiveMessage::Other);
        }
        Ok(LiveMessage::Audio { audio_base64 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_completed_setup_is_recognized() {
        // Exercise and verify
        assert_eq!(LiveMessage::parse(r#"{"setupComplete":{}}"#), Ok(LiveMessage::SetupComplete));
    }

    #[test]
    fn a_model_turn_gives_the_audio_of_its_parts() {
        // Exercise
        let live_message = LiveMessage::parse(
            r#"{"serverContent":{"modelTurn":{"parts":[{"inlineData":{"mimeType":"audio/pcm;rate=24000","data":"AAAA"}},{"inlineData":{"mimeType":"audio/pcm;rate=24000","data":"BBBB"}}]}}}"#,
        );

        // Verify
        assert_eq!(live_message, Ok(LiveMessage::Audio { audio_base64: vec!["AAAA".to_string(), "BBBB".to_string()] }));
    }

    #[test]
    fn a_completed_turn_ends_the_answer() {
        // Exercise and verify
        assert_eq!(LiveMessage::parse(r#"{"serverContent":{"turnComplete":true}}"#), Ok(LiveMessage::TurnComplete));
    }

    #[test]
    fn a_message_that_is_not_json_is_refused() {
        // Exercise
        let live_message = LiveMessage::parse("not json");

        // Verify
        assert!(live_message.is_err());
    }
}
