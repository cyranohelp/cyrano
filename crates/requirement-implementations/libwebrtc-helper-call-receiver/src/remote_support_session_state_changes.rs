use cyrano_ai_support_session::{HelperVoice, PixelRect, RemoteSupportSessionState};
use libwebrtc::prelude::PeerConnectionState;

/// How a remote support session's state changes, from what its peer
/// connection, its signaling and the user report. Once not connected or
/// ended, it stays so.
pub(crate) trait RemoteSupportSessionStateChanges {
    /// Whether the remote support session is over, whatever the reason.
    fn is_over(&self) -> bool;

    /// The peer connection is now in `connection_state`. The helper's
    /// microphone is then as `helper_microphone_on` says: the last state that
    /// their support app sent, which may arrive before the two connect, or on
    /// before any.
    fn connection_changed(&mut self, connection_state: PeerConnectionState, helper_microphone_on: bool);

    /// One of the data channels closed: the helper's support app closes
    /// them as its tab closes, long before the peer connection notices the
    /// loss. Only a connected remote support session ends: before, a
    /// failure of the peer connection says why.
    fn data_channel_closed(&mut self);

    /// The helper points at `pointer`, or nowhere.
    fn pointer_moved(&mut self, pointer: Option<PixelRect>);

    /// The helper turned their microphone on or off, while connected: before,
    /// `connection_changed` takes it.
    fn helper_microphone_changed(&mut self, microphone_on: bool);

    /// The helper's voice is now as loud as `level`, from 0 to 1.
    fn helper_voice_level_changed(&mut self, level: f32);

    /// The remote support session could not be set up: the support app that
    /// called did not join in time, or the signaling or the peer connection
    /// failed before the two connected.
    fn setup_failed(&mut self);

    /// Either side ended it.
    fn ended(&mut self);
}

impl RemoteSupportSessionStateChanges for RemoteSupportSessionState {
    fn is_over(&self) -> bool {
        match self {
            RemoteSupportSessionState::Connecting | RemoteSupportSessionState::Connected { .. } => false,
            RemoteSupportSessionState::NotConnected | RemoteSupportSessionState::Ended => true,
        }
    }

    fn connection_changed(&mut self, connection_state: PeerConnectionState, helper_microphone_on: bool) {
        *self = match (*self, connection_state) {
            // Nothing is heard yet.
            (RemoteSupportSessionState::Connecting, PeerConnectionState::Connected) => {
                RemoteSupportSessionState::Connected {
                    pointer: None,
                    helper_voice: HelperVoice { microphone_on: helper_microphone_on, level: 0.0 },
                }
            }
            // ICE found no path between the two.
            (RemoteSupportSessionState::Connecting, PeerConnectionState::Failed) => {
                RemoteSupportSessionState::NotConnected
            }
            (RemoteSupportSessionState::Connected { .. }, PeerConnectionState::Failed) => {
                RemoteSupportSessionState::Ended
            }
            (
                RemoteSupportSessionState::Connecting | RemoteSupportSessionState::Connected { .. },
                PeerConnectionState::Closed,
            ) => RemoteSupportSessionState::Ended,
            // A disconnection may recover; libwebrtc reports a failure if it
            // does not.
            (
                state,
                PeerConnectionState::New
                | PeerConnectionState::Connecting
                | PeerConnectionState::Connected
                | PeerConnectionState::Disconnected,
            ) => state,
            (
                state @ (RemoteSupportSessionState::NotConnected | RemoteSupportSessionState::Ended),
                PeerConnectionState::Failed | PeerConnectionState::Closed,
            ) => state,
        };
    }

    fn data_channel_closed(&mut self) {
        if let RemoteSupportSessionState::Connected { .. } = self {
            *self = RemoteSupportSessionState::Ended;
        }
    }

    fn pointer_moved(&mut self, pointer: Option<PixelRect>) {
        if let RemoteSupportSessionState::Connected { pointer: connected_pointer, .. } = self {
            *connected_pointer = pointer;
        }
    }

    fn helper_microphone_changed(&mut self, microphone_on: bool) {
        if let RemoteSupportSessionState::Connected { helper_voice, .. } = self {
            helper_voice.microphone_on = microphone_on;
        }
    }

    fn helper_voice_level_changed(&mut self, level: f32) {
        if let RemoteSupportSessionState::Connected { helper_voice, .. } = self {
            helper_voice.level = level;
        }
    }

    fn setup_failed(&mut self) {
        if let RemoteSupportSessionState::Connecting = self {
            *self = RemoteSupportSessionState::NotConnected;
        }
    }

    fn ended(&mut self) {
        if !self.is_over() {
            *self = RemoteSupportSessionState::Ended;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_connected_peer_connection_connects_the_remote_support_session_with_no_pointer() {
        // Setup SUT
        let mut remote_support_session_state = RemoteSupportSessionState::Connecting;

        // Exercise
        remote_support_session_state.connection_changed(PeerConnectionState::Connected, true);

        // Verify
        assert_eq!(
            remote_support_session_state,
            RemoteSupportSessionState::Connected {
                pointer: None,
                helper_voice: HelperVoice { microphone_on: true, level: 0.0 }
            }
        );
    }

    #[test]
    fn a_helpers_microphone_turned_off_before_connecting_is_off_once_connected() {
        // Setup SUT
        let mut remote_support_session_state = RemoteSupportSessionState::Connecting;

        // Exercise
        remote_support_session_state.connection_changed(PeerConnectionState::Connected, false);

        // Verify
        assert_eq!(
            remote_support_session_state,
            RemoteSupportSessionState::Connected {
                pointer: None,
                helper_voice: HelperVoice { microphone_on: false, level: 0.0 }
            }
        );
    }

    #[test]
    fn a_peer_connection_that_fails_before_connecting_leaves_the_remote_support_session_not_connected() {
        // Setup SUT
        let mut remote_support_session_state = RemoteSupportSessionState::Connecting;
        remote_support_session_state.connection_changed(PeerConnectionState::Connecting, true);

        // Exercise
        remote_support_session_state.connection_changed(PeerConnectionState::Failed, true);

        // Verify
        assert_eq!(remote_support_session_state, RemoteSupportSessionState::NotConnected);
    }

    #[test]
    fn a_peer_connection_that_fails_after_connecting_ends_the_remote_support_session() {
        // Setup SUT
        let mut remote_support_session_state = RemoteSupportSessionState::Connecting;
        remote_support_session_state.connection_changed(PeerConnectionState::Connected, true);

        // Exercise
        remote_support_session_state.connection_changed(PeerConnectionState::Failed, true);

        // Verify
        assert_eq!(remote_support_session_state, RemoteSupportSessionState::Ended);
    }

    #[test]
    fn a_closed_peer_connection_ends_the_remote_support_session() {
        // Setup SUT
        let mut remote_support_session_state = RemoteSupportSessionState::Connecting;
        remote_support_session_state.connection_changed(PeerConnectionState::Connected, true);

        // Exercise
        remote_support_session_state.connection_changed(PeerConnectionState::Closed, true);

        // Verify
        assert_eq!(remote_support_session_state, RemoteSupportSessionState::Ended);
    }

    #[test]
    fn a_data_channel_that_closes_while_connected_ends_the_remote_support_session() {
        // Setup SUT
        let mut remote_support_session_state = RemoteSupportSessionState::Connecting;
        remote_support_session_state.connection_changed(PeerConnectionState::Connected, true);

        // Exercise
        remote_support_session_state.data_channel_closed();

        // Verify
        assert_eq!(remote_support_session_state, RemoteSupportSessionState::Ended);
    }

    #[test]
    fn a_data_channel_that_closes_while_connecting_leaves_the_remote_support_session_connecting() {
        // Setup SUT
        let mut remote_support_session_state = RemoteSupportSessionState::Connecting;

        // Exercise
        remote_support_session_state.data_channel_closed();

        // Verify
        assert_eq!(remote_support_session_state, RemoteSupportSessionState::Connecting);
    }

    #[test]
    fn a_disconnection_keeps_the_remote_support_session_connected_with_its_pointer() {
        // Setup SUT
        let mut remote_support_session_state = RemoteSupportSessionState::Connecting;
        remote_support_session_state.connection_changed(PeerConnectionState::Connected, true);
        remote_support_session_state.pointer_moved(Some(PixelRect { x: 10.0, y: 20.0, width: 40.0, height: 30.0 }));

        // Exercise
        remote_support_session_state.connection_changed(PeerConnectionState::Disconnected, true);

        // Verify
        assert_eq!(
            remote_support_session_state,
            RemoteSupportSessionState::Connected {
                pointer: Some(PixelRect { x: 10.0, y: 20.0, width: 40.0, height: 30.0 }),
                helper_voice: HelperVoice { microphone_on: true, level: 0.0 }
            }
        );
    }

    #[test]
    fn the_pointer_moves_while_connected() {
        // Setup SUT
        let mut remote_support_session_state = RemoteSupportSessionState::Connecting;
        remote_support_session_state.connection_changed(PeerConnectionState::Connected, true);

        // Exercise
        remote_support_session_state.pointer_moved(Some(PixelRect { x: 640.0, y: 360.0, width: 40.0, height: 30.0 }));

        // Verify
        assert_eq!(
            remote_support_session_state,
            RemoteSupportSessionState::Connected {
                pointer: Some(PixelRect { x: 640.0, y: 360.0, width: 40.0, height: 30.0 }),
                helper_voice: HelperVoice { microphone_on: true, level: 0.0 }
            }
        );
    }

    #[test]
    fn the_helpers_microphone_turns_off_while_connected() {
        // Setup SUT
        let mut remote_support_session_state = RemoteSupportSessionState::Connecting;
        remote_support_session_state.connection_changed(PeerConnectionState::Connected, true);

        // Exercise
        remote_support_session_state.helper_microphone_changed(false);

        // Verify
        assert_eq!(
            remote_support_session_state,
            RemoteSupportSessionState::Connected {
                pointer: None,
                helper_voice: HelperVoice { microphone_on: false, level: 0.0 }
            }
        );
    }

    #[test]
    fn the_helpers_voice_level_changes_while_connected() {
        // Setup SUT
        let mut remote_support_session_state = RemoteSupportSessionState::Connecting;
        remote_support_session_state.connection_changed(PeerConnectionState::Connected, true);

        // Exercise
        remote_support_session_state.helper_voice_level_changed(0.5);

        // Verify
        assert_eq!(
            remote_support_session_state,
            RemoteSupportSessionState::Connected {
                pointer: None,
                helper_voice: HelperVoice { microphone_on: true, level: 0.5 }
            }
        );
    }

    #[test]
    fn a_pointer_while_connecting_is_ignored() {
        // Setup SUT
        let mut remote_support_session_state = RemoteSupportSessionState::Connecting;

        // Exercise
        remote_support_session_state.pointer_moved(Some(PixelRect { x: 640.0, y: 360.0, width: 40.0, height: 30.0 }));

        // Verify
        assert_eq!(remote_support_session_state, RemoteSupportSessionState::Connecting);
    }

    #[test]
    fn a_connecting_remote_support_session_whose_setup_fails_is_not_connected() {
        // Setup SUT
        let mut remote_support_session_state = RemoteSupportSessionState::Connecting;

        // Exercise
        remote_support_session_state.setup_failed();

        // Verify
        assert_eq!(remote_support_session_state, RemoteSupportSessionState::NotConnected);
    }

    #[test]
    fn a_connected_remote_support_session_that_either_side_ends_is_ended() {
        // Setup SUT
        let mut remote_support_session_state = RemoteSupportSessionState::Connecting;
        remote_support_session_state.connection_changed(PeerConnectionState::Connected, true);

        // Exercise
        remote_support_session_state.ended();

        // Verify
        assert_eq!(remote_support_session_state, RemoteSupportSessionState::Ended);
    }

    #[test]
    fn a_remote_support_session_not_connected_stays_so_when_its_peer_connection_closes() {
        // Setup SUT
        let mut remote_support_session_state = RemoteSupportSessionState::Connecting;
        remote_support_session_state.setup_failed();

        // Exercise
        remote_support_session_state.connection_changed(PeerConnectionState::Closed, true);

        // Verify
        assert_eq!(remote_support_session_state, RemoteSupportSessionState::NotConnected);
    }

    #[test]
    fn a_remote_support_session_not_connected_stays_so_when_ended() {
        // Setup SUT
        let mut remote_support_session_state = RemoteSupportSessionState::Connecting;
        remote_support_session_state.connection_changed(PeerConnectionState::Failed, true);

        // Exercise
        remote_support_session_state.ended();

        // Verify
        assert_eq!(remote_support_session_state, RemoteSupportSessionState::NotConnected);
    }
}
