use cyrano_support_protocol::{RoomContent, RoomMessage, RoomMessageOpenError};
use wasm_bindgen::JsError;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::js_error::js_error;
use crate::{Role, SupportKey};

/// The keys of a support key's room: the join token that lets a connection
/// in, and the signaling key of its room messages. Free it with `free()`
/// once the support app locks.
#[wasm_bindgen]
pub struct RoomKeys {
    room_keys: cyrano_support_protocol::RoomKeys,
}

#[wasm_bindgen]
impl RoomKeys {
    /// `new RoomKeys(supportKey: SupportKey)`: derives the room's keys.
    #[wasm_bindgen(constructor)]
    pub fn new(#[wasm_bindgen(js_name = supportKey)] support_key: &SupportKey) -> RoomKeys {
        RoomKeys { room_keys: cyrano_support_protocol::RoomKeys::derive(&support_key.support_key) }
    }

    /// `joinToken(): string`: the `joinToken` of `joinRoom`, in base64url.
    #[wasm_bindgen(js_name = joinToken)]
    pub fn join_token(&self) -> String {
        self.room_keys.join_token().to_text()
    }

    /// `seal(senderRole: Role, content: string): string`: the room message, in
    /// base64url as `send` carries it, of `content`, the JSON of a room
    /// message's content such as `{"type":"ready","remoteSupportSessionId":…}`.
    /// Throws `invalidRole` or `invalidContent`.
    pub fn seal(
        &self,
        #[wasm_bindgen(js_name = senderRole)] sender_role: Role,
        content: &str,
    ) -> Result<String, JsError> {
        let sender_role = sender_role.to_protocol().ok_or_else(|| js_error("invalidRole", "not a role"))?;
        let room_content = RoomContent::from_json(content).map_err(|error| js_error("invalidContent", error))?;
        let room_message = RoomMessage::seal(&self.room_keys, sender_role, &room_content);
        Ok(room_message.to_text())
    }

    /// `open(recipientRole: Role, message: string): string`: the JSON of the
    /// content of a room message in base64url, as the relay server passes
    /// it, which the other role sealed. Throws `invalidRole`, `cannotDecrypt`
    /// or `invalidContent`.
    pub fn open(
        &self,
        #[wasm_bindgen(js_name = recipientRole)] recipient_role: Role,
        message: &str,
    ) -> Result<String, JsError> {
        let recipient_role = recipient_role.to_protocol().ok_or_else(|| js_error("invalidRole", "not a role"))?;
        let room_message = RoomMessage::from_text(message)
            .ok_or_else(|| js_error("cannotDecrypt", "not base64url without padding"))?;
        let room_content = room_message.open(&self.room_keys, recipient_role).map_err(|error| match &error {
            RoomMessageOpenError::CannotDecrypt => js_error("cannotDecrypt", &error),
            RoomMessageOpenError::InvalidContent(_) => js_error("invalidContent", &error),
        })?;
        Ok(room_content.to_json())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_support_app_opens_what_the_desktop_app_sealed() {
        // Setup SUT
        let support_key = SupportKey::generate();
        let desktop_app_room_keys = RoomKeys::new(&support_key);
        let support_app_room_keys = RoomKeys::new(&SupportKey::from_text(&support_key.to_text()).unwrap());
        let content = r#"{"type":"open","remoteSupportSessionId":"AAAAAAAAAAAAAAAAAAAAAA","helperCallId":"AQEBAQEBAQEBAQEBAQEBAQ","userName":"Goda"}"#;

        // Exercise
        let message = desktop_app_room_keys.seal(Role::DesktopApp, content).unwrap();

        // Verify
        assert_eq!(support_app_room_keys.open(Role::SupportApp, &message).unwrap(), content);
    }

    #[test]
    fn both_sides_of_a_support_key_join_with_the_same_token() {
        // Setup SUT
        let support_key = SupportKey::generate();

        // Exercise
        let support_app_room_keys = RoomKeys::new(&SupportKey::from_text(&support_key.to_text()).unwrap());

        // Verify
        assert_eq!(support_app_room_keys.join_token(), RoomKeys::new(&support_key).join_token());
    }
}
