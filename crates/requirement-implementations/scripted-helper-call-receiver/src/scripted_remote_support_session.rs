use std::sync::{Arc, Mutex};
use std::time::Duration;

use cyrano_ai_support_session::{RemoteSupportSession, RemoteSupportSessionState};

use crate::scripted_helper_call_receiver::{Script, lock};

/// One remote support session of `ScriptedHelperCallReceiver`, which
/// records what `AiSupportSession` does with it.
pub(crate) struct ScriptedRemoteSupportSession {
    script: Arc<Mutex<Script>>,
    timeline: Arc<[(Duration, RemoteSupportSessionState)]>,
    remote_support_session_index: usize,
}

impl ScriptedRemoteSupportSession {
    pub(crate) fn new(
        script: Arc<Mutex<Script>>,
        timeline: Arc<[(Duration, RemoteSupportSessionState)]>,
        remote_support_session_index: usize,
    ) -> ScriptedRemoteSupportSession {
        ScriptedRemoteSupportSession { script, timeline, remote_support_session_index }
    }
}

impl RemoteSupportSession for ScriptedRemoteSupportSession {
    fn state(&self) -> RemoteSupportSessionState {
        let script = lock(&self.script);
        let remote_support_session_record = &script.remote_support_sessions[self.remote_support_session_index];
        remote_support_session_record.set_state.unwrap_or_else(|| {
            let elapsed = remote_support_session_record.started.elapsed();
            self.timeline
                .iter()
                .rev()
                .find(|(from, _)| elapsed >= *from)
                .map_or(RemoteSupportSessionState::Connecting, |(_, remote_support_session_state)| {
                    *remote_support_session_state
                })
        })
    }

    fn set_microphone_on(&self, on: bool) {
        lock(&self.script).remote_support_sessions[self.remote_support_session_index].microphone_settings.push(on);
    }

    fn microphone_available(&self) -> bool {
        lock(&self.script).remote_support_sessions[self.remote_support_session_index].microphone_available
    }
}

impl Drop for ScriptedRemoteSupportSession {
    fn drop(&mut self) {
        lock(&self.script).remote_support_sessions[self.remote_support_session_index].dropped = true;
    }
}
