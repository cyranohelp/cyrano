use crate::logic::Context;
use crate::logic::click_watch::ClickWatch;
use crate::{PixelRect, RemoteSupportSession, RemoteSupportSessionState, SoundEffect};

/// A remote support session that connects or is connected, as the activity
/// holds it: what was last polled of it, and what the user did.
pub(super) struct LiveRemoteSupportSession {
    remote_support_session: Box<dyn RemoteSupportSession>,
    /// The state last polled.
    pub(super) remote_support_session_state: RemoteSupportSessionState,
    /// Whether the user wants the microphone on.
    pub(super) microphone_on: bool,
    /// Whether the microphone could open, as last polled: the user's
    /// microphone shows off while it could not.
    pub(super) microphone_available: bool,
    /// What the helper pointed at when the user last clicked: following
    /// the pointer, they are done with it, so it stays hidden until the
    /// helper points elsewhere.
    pub(super) clicked_pointer: Option<PixelRect>,
    click_watch: ClickWatch,
    /// Whether the two have connected: its end then rings, as their
    /// connecting did.
    has_connected: bool,
}

impl LiveRemoteSupportSession {
    /// Holds the remote support session just opened, with the rising bell
    /// if it is already connected.
    pub(super) fn open(remote_support_session: Box<dyn RemoteSupportSession>, context: &Context) -> Self {
        let mut live_remote_support_session = LiveRemoteSupportSession {
            remote_support_session_state: remote_support_session.state(),
            microphone_available: remote_support_session.microphone_available(),
            remote_support_session,
            microphone_on: true,
            clicked_pointer: None,
            click_watch: ClickWatch::default(),
            has_connected: false,
        };
        live_remote_support_session.ring_when_connected(false, context);
        live_remote_support_session
    }

    /// Reads the remote support session's state and its microphone again,
    /// and follows what changed.
    pub(super) fn poll(&mut self, context: &Context) {
        let was_connected = self.connected();
        self.remote_support_session_state = self.remote_support_session.state();
        self.ring_when_connected(was_connected, context);
        self.microphone_available = self.remote_support_session.microphone_available();
        self.watch_clicks(context);
    }

    pub(super) fn set_microphone_on(&mut self, microphone_on: bool) {
        self.remote_support_session.set_microphone_on(microphone_on);
        self.microphone_on = microphone_on;
    }

    /// Ends the remote support session, dropping it, with the falling bell
    /// when the two had connected, however it ends.
    pub(super) fn end(self, context: &Context) {
        if self.has_connected {
            context.play_sound_effect(SoundEffect::BellFalling);
        }
    }

    fn connected(&self) -> bool {
        matches!(self.remote_support_session_state, RemoteSupportSessionState::Connected { .. })
    }

    /// Plays the rising bell when the state just polled is connected and the
    /// one before was not, as `was_connected` says: the two have just
    /// connected, and a user who is not looking at the screen hears that the
    /// helper now sees and hears them.
    fn ring_when_connected(&mut self, was_connected: bool, context: &Context) {
        if self.connected() && !was_connected {
            context.play_sound_effect(SoundEffect::BellRising);
            self.has_connected = true;
        }
    }

    /// Sees the user's clicks anywhere but on the panel, which
    /// hide the helper's pointer, and shows it again once they point
    /// nowhere or elsewhere. Where his clicks cannot be seen, or while the
    /// pointer observer's polls fail, the pointer stays until the helper
    /// points nowhere or elsewhere: nothing waits for the user's click.
    fn watch_clicks(&mut self, context: &Context) {
        let pointer = match self.remote_support_session_state {
            RemoteSupportSessionState::Connected { pointer, .. } => pointer,
            RemoteSupportSessionState::Connecting
            | RemoteSupportSessionState::NotConnected
            | RemoteSupportSessionState::Ended => None,
        };
        if pointer != self.clicked_pointer {
            self.clicked_pointer = None;
        }
        if self.click_watch.click_outside_panel(context).is_some() && pointer.is_some() {
            self.clicked_pointer = pointer;
        }
    }
}
