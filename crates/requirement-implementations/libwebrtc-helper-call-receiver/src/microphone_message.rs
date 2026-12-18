use serde::{Deserialize, Serialize};

/// A message on the data channel `microphone`, `{ "on" }`: whether the
/// microphone of its sender is on. The helper's is parsed from the untrusted
/// JSON that their browser sends; the user's is the desktop app's own. A
/// muted microphone sends silence, which alone cannot tell muting from quiet.
/// A field it does not know is ignored: the support app deploys ahead of the
/// released desktop apps, and may add one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub(crate) struct MicrophoneMessage {
    pub(crate) on: bool,
}

impl MicrophoneMessage {
    /// None when the message is not JSON of that shape.
    pub(crate) fn parse(message: &[u8]) -> Option<MicrophoneMessage> {
        serde_json::from_slice(message).ok()
    }

    pub(crate) fn to_json(self) -> String {
        // A struct of one boolean always serializes.
        serde_json::to_string(&self).expect("a microphone message serializes")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_microphone_turned_off_parses() {
        // Exercise
        let microphone_message = MicrophoneMessage::parse(br#"{"on": false}"#);

        // Verify
        assert_eq!(microphone_message, Some(MicrophoneMessage { on: false }));
    }

    #[test]
    fn the_users_microphone_turned_off_is_written_as_the_support_protocol_says() {
        // Exercise
        let json = MicrophoneMessage { on: false }.to_json();

        // Verify
        assert_eq!(json, r#"{"on":false}"#);
    }

    #[test]
    fn a_microphone_message_with_a_field_added_later_parses() {
        // Exercise
        let microphone_message = MicrophoneMessage::parse(br#"{"on": true, "level": 0.5}"#);

        // Verify
        assert_eq!(microphone_message, Some(MicrophoneMessage { on: true }));
    }

    #[test]
    fn a_message_without_its_state_is_rejected() {
        // Exercise
        let microphone_message = MicrophoneMessage::parse(br#"{"muted": true}"#);

        // Verify
        assert_eq!(microphone_message, None);
    }
}
