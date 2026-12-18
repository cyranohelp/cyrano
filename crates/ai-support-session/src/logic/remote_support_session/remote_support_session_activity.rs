use std::time::Duration;

use super::live_remote_support_session::LiveRemoteSupportSession;
use crate::logic::activity::Activity;
use crate::logic::timing::REMOTE_SUPPORT_SESSION_ENDED_SHOWN_FOR;
use crate::logic::{Context, transitions};
use crate::{Helper, Phase, RemoteSupportSession, RemoteSupportSessionPhase, RemoteSupportSessionState};

/// The remote support session that answers a helper call, from the
/// answer until the panel closes. It holds the remote support session while
/// it connects or is connected, and drops it, which ends it, as soon as it
/// is over.
pub(crate) struct RemoteSupportSessionActivity {
    helper: Helper,
    progress: RemoteSupportSessionProgress,
}

enum RemoteSupportSessionProgress {
    /// Connecting or connected.
    Live(LiveRemoteSupportSession),
    NotConnected,
    Ended {
        since: Duration,
    },
}

impl RemoteSupportSessionActivity {
    /// Holds `remote_support_session`, which answers the helper call of
    /// `helper`, after the voice stops, so that the remote support session
    /// does not carry it: their support app that called joins it at once.
    pub(crate) fn answer(
        helper: Helper,
        remote_support_session: Box<dyn RemoteSupportSession>,
        context: &mut Context,
    ) -> Activity {
        context.stop_speaking();
        let live_remote_support_session = LiveRemoteSupportSession::open(remote_support_session, context);
        RemoteSupportSessionActivity {
            helper,
            progress: RemoteSupportSessionProgress::Live(live_remote_support_session),
        }
        .follow(context)
    }

    pub(crate) fn advance(mut self, context: &mut Context) -> Activity {
        match &mut self.progress {
            RemoteSupportSessionProgress::Live(live_remote_support_session) => {
                live_remote_support_session.poll(context);
                self.follow(context)
            }
            RemoteSupportSessionProgress::Ended { since, .. }
                if (context.now() - *since) >= REMOTE_SUPPORT_SESSION_ENDED_SHOWN_FOR =>
            {
                transitions::return_to_idle(context)
            }
            RemoteSupportSessionProgress::NotConnected | RemoteSupportSessionProgress::Ended { .. } => {
                Activity::RemoteSupportSession(self)
            }
        }
    }

    /// Ends a remote support session that connects or is connected.
    pub(crate) fn end(self, context: &mut Context) -> Activity {
        match self.progress {
            RemoteSupportSessionProgress::Live(live_remote_support_session) => {
                live_remote_support_session.end(context);
                let progress = RemoteSupportSessionProgress::Ended { since: context.now() };
                Activity::RemoteSupportSession(RemoteSupportSessionActivity { helper: self.helper, progress })
            }
            RemoteSupportSessionProgress::NotConnected | RemoteSupportSessionProgress::Ended { .. } => {
                Activity::RemoteSupportSession(self)
            }
        }
    }

    pub(crate) fn set_microphone_on(mut self, microphone_on: bool) -> Activity {
        if let RemoteSupportSessionProgress::Live(live_remote_support_session) = &mut self.progress {
            live_remote_support_session.set_microphone_on(microphone_on);
        }
        Activity::RemoteSupportSession(self)
    }

    /// Closes the screen that ends a remote support session. One that
    /// connects or is connected has none: it is ended.
    pub(crate) fn close(self, context: &mut Context) -> Activity {
        match self.progress {
            RemoteSupportSessionProgress::NotConnected | RemoteSupportSessionProgress::Ended { .. } => {
                transitions::stop_speaking_and_return_to_idle(context)
            }
            RemoteSupportSessionProgress::Live(_) => Activity::RemoteSupportSession(self),
        }
    }

    pub(crate) fn phase(&self) -> Phase {
        let remote_support_session_phase = match &self.progress {
            RemoteSupportSessionProgress::Live(live_remote_support_session) => {
                let microphone_on =
                    live_remote_support_session.microphone_on && live_remote_support_session.microphone_available;
                match live_remote_support_session.remote_support_session_state {
                    RemoteSupportSessionState::Connected { pointer, helper_voice } => {
                        RemoteSupportSessionPhase::Connected {
                            pointer: pointer.filter(|_| pointer != live_remote_support_session.clicked_pointer),
                            microphone_on,
                            helper_voice,
                        }
                    }
                    // The other states are left as soon as they are polled.
                    RemoteSupportSessionState::Connecting
                    | RemoteSupportSessionState::NotConnected
                    | RemoteSupportSessionState::Ended => RemoteSupportSessionPhase::Connecting { microphone_on },
                }
            }
            RemoteSupportSessionProgress::NotConnected => RemoteSupportSessionPhase::NotConnected,
            RemoteSupportSessionProgress::Ended { .. } => RemoteSupportSessionPhase::Ended,
        };
        Phase::RemoteSupportSession { helper: self.helper.clone(), remote_support_session_phase }
    }

    /// Whether the remote support session connects or is connected.
    pub(crate) fn live(&self) -> bool {
        match self.progress {
            RemoteSupportSessionProgress::Live(_) => true,
            RemoteSupportSessionProgress::NotConnected | RemoteSupportSessionProgress::Ended { .. } => false,
        }
    }

    /// Moves on from a live remote support session whose state says that it is over.
    fn follow(self, context: &mut Context) -> Activity {
        let RemoteSupportSessionProgress::Live(live_remote_support_session) = &self.progress else {
            return Activity::RemoteSupportSession(self);
        };
        let progress = match live_remote_support_session.remote_support_session_state {
            RemoteSupportSessionState::Connecting | RemoteSupportSessionState::Connected { .. } => {
                return Activity::RemoteSupportSession(self);
            }
            RemoteSupportSessionState::NotConnected => RemoteSupportSessionProgress::NotConnected,
            RemoteSupportSessionState::Ended => RemoteSupportSessionProgress::Ended { since: context.now() },
        };
        if let RemoteSupportSessionProgress::Live(live_remote_support_session) = self.progress {
            live_remote_support_session.end(context);
        }
        Activity::RemoteSupportSession(RemoteSupportSessionActivity { helper: self.helper, progress })
    }
}
