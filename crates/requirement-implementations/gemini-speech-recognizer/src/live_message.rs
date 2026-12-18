use serde_json::Value;

/// The server messages of Gemini's Live API that a transcription stream
/// reads. Each is untrusted JSON, parsed here once.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum LiveMessage {
    /// The session is set up and takes audio.
    SetupComplete,
    /// What Gemini has heard, in the independent fields of one
    /// `serverContent`, any of which one message may carry together.
    ServerContent {
        /// The current segment's words so far, which replace those before.
        interim_transcription: Option<String>,
        /// A segment's final transcription: a piece of the turn's final
        /// transcript.
        final_transcription: Option<String>,
        /// Gemini has finished a turn, which it says with
        /// `generationComplete` or `turnComplete`, whichever comes first.
        turn_complete: bool,
    },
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
        let transcription_text =
            |field: &str| server_content[field]["text"].as_str().map(|transcription| transcription.to_string());
        let interim_transcription = transcription_text("interimInputTranscription");
        let final_transcription = transcription_text("inputTranscription");
        let turn_complete = server_content["generationComplete"] == true || server_content["turnComplete"] == true;
        Ok(if interim_transcription.is_none() && final_transcription.is_none() && !turn_complete {
            LiveMessage::Other
        } else {
            LiveMessage::ServerContent { interim_transcription, final_transcription, turn_complete }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_interim_transcription_gives_its_text() {
        // Exercise and verify
        assert_eq!(
            LiveMessage::parse(r#"{"serverContent":{"interimInputTranscription":{"text":"kaip atsispausdinti"}}}"#),
            Ok(LiveMessage::ServerContent {
                interim_transcription: Some("kaip atsispausdinti".to_string()),
                final_transcription: None,
                turn_complete: false
            })
        );
    }

    #[test]
    fn a_final_transcription_gives_its_text() {
        // Exercise and verify
        assert_eq!(
            LiveMessage::parse(r#"{"serverContent":{"inputTranscription":{"text":"kaip atsispausdinti laišką"}}}"#),
            Ok(LiveMessage::ServerContent {
                interim_transcription: None,
                final_transcription: Some("kaip atsispausdinti laišką".to_string()),
                turn_complete: false
            })
        );
    }

    #[test]
    fn a_complete_generation_completes_the_turn() {
        // Exercise and verify
        assert_eq!(
            LiveMessage::parse(r#"{"serverContent":{"generationComplete":true}}"#),
            Ok(LiveMessage::ServerContent {
                interim_transcription: None,
                final_transcription: None,
                turn_complete: true
            })
        );
    }

    #[test]
    fn a_complete_turn_completes_the_turn() {
        // Exercise and verify
        assert_eq!(
            LiveMessage::parse(r#"{"serverContent":{"turnComplete":true}}"#),
            Ok(LiveMessage::ServerContent {
                interim_transcription: None,
                final_transcription: None,
                turn_complete: true
            })
        );
    }

    #[test]
    fn a_final_transcription_and_a_complete_turn_in_one_message_are_both_kept() {
        // Exercise and verify
        assert_eq!(
            LiveMessage::parse(
                r#"{"serverContent":{"inputTranscription":{"text":"Ką man daryti?"},"turnComplete":true}}"#
            ),
            Ok(LiveMessage::ServerContent {
                interim_transcription: None,
                final_transcription: Some("Ką man daryti?".to_string()),
                turn_complete: true
            })
        );
    }

    #[test]
    fn an_interim_and_a_final_transcription_in_one_message_are_both_kept() {
        // Exercise and verify
        assert_eq!(
            LiveMessage::parse(
                r#"{"serverContent":{"interimInputTranscription":{"text":"Ką man"},"inputTranscription":{"text":"Ką man daryti?"}}}"#
            ),
            Ok(LiveMessage::ServerContent {
                interim_transcription: Some("Ką man".to_string()),
                final_transcription: Some("Ką man daryti?".to_string()),
                turn_complete: false
            })
        );
    }

    #[test]
    fn the_setup_answer_completes_the_setup() {
        // Exercise and verify
        assert_eq!(LiveMessage::parse(r#"{"setupComplete":{}}"#), Ok(LiveMessage::SetupComplete));
    }

    #[test]
    fn voice_activity_is_another_message() {
        // Exercise and verify
        assert_eq!(
            LiveMessage::parse(r#"{"serverContent":{},"voiceActivity":{"type":"ACTIVITY_END","audioOffset":"3.0s"}}"#),
            Ok(LiveMessage::Other)
        );
    }
}
