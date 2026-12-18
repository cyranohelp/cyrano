use serde::{Deserialize, Serialize};

use crate::{HelperCallId, RemoteSupportSessionId, UserName, UserPhoto};

/// What a room message carries, a helper call's or the signaling of the
/// remote support session that answers it: a JSON object whose `type` names
/// it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum RoomContent {
    /// From the desktop app, once the user answers the helper call of
    /// `helper_call_id`: the remote support session that answers it opens.
    /// It carries the user's name and photo as they are now, which the
    /// helper sees.
    Open {
        remote_support_session_id: RemoteSupportSessionId,
        helper_call_id: HelperCallId,
        user_name: UserName,
        /// None when the user has no photo.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        user_photo: Option<UserPhoto>,
    },
    /// From the support app that made the helper call that the `open`
    /// names: it is ready for the offer.
    Ready { remote_support_session_id: RemoteSupportSessionId },
    /// From the desktop app, with every ICE candidate gathered.
    Offer { remote_support_session_id: RemoteSupportSessionId, sdp: String },
    /// From the support app, its answer to the offer.
    Answer { remote_support_session_id: RemoteSupportSessionId, sdp: String },
    /// From either side, which ends the remote support session.
    End { remote_support_session_id: RemoteSupportSessionId },
    /// From a support app whose helper calls the user: a helper call.
    /// `sent_at` is when it was sent, in milliseconds since the Unix epoch
    /// by the helper's clock, which the desktop app checks for freshness.
    Call { helper_call_id: HelperCallId, sent_at: u64 },
    /// From the support app that called, whose helper hangs up.
    HangUp { helper_call_id: HelperCallId },
    /// From the desktop app: the helper call rings.
    Ringing { helper_call_id: HelperCallId },
    /// From the desktop app: the user is busy, and the helper call does not
    /// ring, as the desktop app listens, transcribes, looks or checks,
    /// another helper's helper call rings, or a remote support session
    /// connects or is connected; or it rings no more, as the user pressed
    /// the shortcut while it rang.
    Busy { helper_call_id: HelperCallId },
    /// From the desktop app: the user declined the helper call.
    Declined { helper_call_id: HelperCallId },
    /// From the desktop app: the helper call rang for its minute without
    /// an answer.
    NotAnswered { helper_call_id: HelperCallId },
}

impl RoomContent {
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }

    pub fn to_json(&self) -> String {
        // Every field serializes to JSON: strings and numbers.
        serde_json::to_string(self).expect("a room message's content as JSON")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_offer_names_its_fields_in_camel_case() {
        // Exercise
        let json = r#"{"type":"offer","remoteSupportSessionId":"AAAAAAAAAAAAAAAAAAAAAA","sdp":"v=0"}"#;
        let room_content = RoomContent::from_json(json).unwrap();

        // Verify
        assert_eq!(room_content.to_json(), json);
    }

    #[test]
    fn an_open_names_its_fields_in_camel_case() {
        // Exercise
        let json = r#"{"type":"open","remoteSupportSessionId":"AAAAAAAAAAAAAAAAAAAAAA","helperCallId":"AQEBAQEBAQEBAQEBAQEBAQ","userName":"Goda","userPhoto":"_9j_"}"#;
        let room_content = RoomContent::from_json(json).unwrap();

        // Verify
        assert_eq!(room_content.to_json(), json);
    }

    #[test]
    fn an_open_without_a_photo_leaves_it_out() {
        // Exercise
        let json = r#"{"type":"open","remoteSupportSessionId":"AAAAAAAAAAAAAAAAAAAAAA","helperCallId":"AQEBAQEBAQEBAQEBAQEBAQ","userName":"Goda"}"#;
        let room_content = RoomContent::from_json(json).unwrap();

        // Verify
        assert_eq!(room_content.to_json(), json);
    }

    #[test]
    fn an_open_with_a_photo_over_its_limit_is_refused() {
        // Setup SUT
        let user_photo = crate::base64url::encode(&vec![0; UserPhoto::MAXIMUM_LENGTH + 1]);
        let json = format!(
            r#"{{"type":"open","remoteSupportSessionId":"AAAAAAAAAAAAAAAAAAAAAA","helperCallId":"AQEBAQEBAQEBAQEBAQEBAQ","userName":"Goda","userPhoto":"{user_photo}"}}"#
        );

        // Exercise and verify
        assert!(RoomContent::from_json(&json).is_err());
    }

    #[test]
    fn an_open_that_names_no_helper_call_is_refused() {
        // Exercise and verify
        assert!(
            RoomContent::from_json(
                r#"{"type":"open","remoteSupportSessionId":"AAAAAAAAAAAAAAAAAAAAAA","userName":"Goda"}"#
            )
            .is_err()
        );
    }

    #[test]
    fn a_ready_names_its_type_and_remote_support_session() {
        // Exercise
        let json = r#"{"type":"ready","remoteSupportSessionId":"AAAAAAAAAAAAAAAAAAAAAA"}"#;
        let room_content = RoomContent::from_json(json).unwrap();

        // Verify
        assert_eq!(room_content.to_json(), json);
    }

    #[test]
    fn a_call_names_its_fields_in_camel_case() {
        // Exercise
        let json = r#"{"type":"call","helperCallId":"AQEBAQEBAQEBAQEBAQEBAQ","sentAt":1797465600000}"#;
        let room_content = RoomContent::from_json(json).unwrap();

        // Verify
        assert_eq!(room_content.to_json(), json);
    }

    #[test]
    fn a_hang_up_names_its_type_in_camel_case() {
        // Exercise
        let json = r#"{"type":"hangUp","helperCallId":"AQEBAQEBAQEBAQEBAQEBAQ"}"#;
        let room_content = RoomContent::from_json(json).unwrap();

        // Verify
        assert_eq!(room_content.to_json(), json);
    }

    #[test]
    fn a_not_answered_names_its_type_in_camel_case() {
        // Exercise
        let json = r#"{"type":"notAnswered","helperCallId":"AQEBAQEBAQEBAQEBAQEBAQ"}"#;
        let room_content = RoomContent::from_json(json).unwrap();

        // Verify
        assert_eq!(room_content.to_json(), json);
    }

    #[test]
    fn a_call_sent_at_a_negative_time_is_refused() {
        // Exercise and verify
        assert!(
            RoomContent::from_json(r#"{"type":"call","helperCallId":"AQEBAQEBAQEBAQEBAQEBAQ","sentAt":-1}"#).is_err()
        );
    }

    #[test]
    fn an_unknown_type_is_refused() {
        // Exercise and verify
        assert!(RoomContent::from_json(r#"{"type":"received"}"#).is_err());
    }
}
