use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use cyrano_ai_support_session::RemoteSupportSessionState;
use libwebrtc::prelude::{DataChannel, DataChannelInit, DataChannelState, PeerConnection, RtcError};

use crate::microphone_message::MicrophoneMessage;
use crate::remote_support_session_state_changes::RemoteSupportSessionStateChanges;

/// The data channel of both microphones' states, as the support protocol
/// names it.
const MICROPHONE_CHANNEL_LABEL: &str = "microphone";

/// The data channel on which the helper's support app says whether their
/// microphone is on, and the desktop app whether the user's is.
pub(crate) struct MicrophoneChannel {
    data_channel: DataChannel,
    /// The user's microphone's state that the support app was last told:
    /// none until the channel opens.
    told_user_microphone_on: Cell<Option<bool>>,
}

impl MicrophoneChannel {
    /// Opens the channel, and reports the helper's microphone to
    /// `remote_support_session_state`. It keeps the last state received in
    /// `helper_microphone_on`, under the state's lock, whatever the phase:
    /// the support app sends it as the channel opens, which may be before
    /// the peer connection reports the two connected, and connecting takes
    /// it from there.
    pub(crate) fn open(
        peer_connection: &PeerConnection,
        remote_support_session_state: &Arc<Mutex<RemoteSupportSessionState>>,
        helper_microphone_on: &Arc<AtomicBool>,
    ) -> Result<MicrophoneChannel, RtcError> {
        let data_channel = peer_connection.create_data_channel(MICROPHONE_CHANNEL_LABEL, DataChannelInit::default())?;
        let microphone_state = Arc::clone(remote_support_session_state);
        let received_helper_microphone_on = Arc::clone(helper_microphone_on);
        data_channel.on_message(Some(Box::new(move |data_buffer| {
            // The helper's browser may send anything: a message that is not a
            // microphone's state is ignored.
            let Some(microphone_message) = MicrophoneMessage::parse(data_buffer.data) else {
                return;
            };
            let mut remote_support_session_state = microphone_state.lock().unwrap_or_else(PoisonError::into_inner);
            received_helper_microphone_on.store(microphone_message.on, Ordering::Relaxed);
            remote_support_session_state.helper_microphone_changed(microphone_message.on);
        })));
        Ok(MicrophoneChannel { data_channel, told_user_microphone_on: Cell::new(None) })
    }

    pub(crate) fn data_channel(&self) -> &DataChannel {
        &self.data_channel
    }

    /// Tells the support app whether the user's microphone is on, once the
    /// channel is open and whenever it changes. A message that fails to go
    /// is sent again at the next call.
    pub(crate) fn tell_user_microphone(&self, user_microphone_on: bool) {
        let data_channel_open = self.data_channel.state() == DataChannelState::Open;
        let Some(microphone_message) =
            message_to_tell(self.told_user_microphone_on.get(), data_channel_open, user_microphone_on)
        else {
            return;
        };
        if self.data_channel.send(microphone_message.to_json().as_bytes(), false).is_ok() {
            self.told_user_microphone_on.set(Some(user_microphone_on));
        }
    }
}

/// The message that tells the support app `user_microphone_on`: none while
/// the channel is not open, or when it was told that already.
fn message_to_tell(
    told_user_microphone_on: Option<bool>,
    data_channel_open: bool,
    user_microphone_on: bool,
) -> Option<MicrophoneMessage> {
    (data_channel_open && told_user_microphone_on != Some(user_microphone_on))
        .then_some(MicrophoneMessage { on: user_microphone_on })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_users_microphone_is_told_as_the_channel_opens() {
        // Exercise
        let microphone_message = message_to_tell(None, true, true);

        // Verify
        assert_eq!(microphone_message, Some(MicrophoneMessage { on: true }));
    }

    #[test]
    fn nothing_is_told_before_the_channel_opens() {
        // Exercise
        let microphone_message = message_to_tell(None, false, true);

        // Verify
        assert_eq!(microphone_message, None);
    }

    #[test]
    fn the_users_microphone_turned_off_is_told() {
        // Exercise
        let microphone_message = message_to_tell(Some(true), true, false);

        // Verify
        assert_eq!(microphone_message, Some(MicrophoneMessage { on: false }));
    }

    #[test]
    fn a_state_already_told_is_not_told_again() {
        // Exercise
        let microphone_message = message_to_tell(Some(false), true, false);

        // Verify
        assert_eq!(microphone_message, None);
    }
}
