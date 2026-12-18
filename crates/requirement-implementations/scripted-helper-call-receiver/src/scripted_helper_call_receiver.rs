use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use cyrano_ai_support_session::{
    Helper, HelperCall, HelperCallReceiver, RemoteSupportSession, RemoteSupportSessionState,
};

use crate::HelperCallReply;
use crate::scripted_helper_call::ScriptedHelperCall;
use crate::scripted_remote_support_session::ScriptedRemoteSupportSession;

/// Makes the helper calls that the test asks for, or those of the helper
/// call schedule at their times, and records what `AiSupportSession` replies
/// to them, and the remote support sessions that answer them. A remote
/// support session connects until the test sets its state, or, opened with a
/// timeline, goes through the timeline's states.
#[derive(Clone, Default)]
pub struct ScriptedHelperCallReceiver {
    script: Arc<Mutex<Script>>,
    /// Each state, from its time after the remote support session opens. Empty when
    /// the test sets the states.
    timeline: Arc<[(Duration, RemoteSupportSessionState)]>,
}

#[derive(Default)]
pub(crate) struct Script {
    pub(crate) remote_support_sessions: Vec<RemoteSupportSessionRecord>,
    pub(crate) helper_calls: Vec<HelperCallRecord>,
    /// The helper of each helper call to come, and when, from the
    /// receiver's creation, as the demo schedules them.
    scheduled_helper_calls: Vec<(Instant, Helper)>,
}

/// One helper call, as the test made it and `AiSupportSession` replied to it.
pub(crate) struct HelperCallRecord {
    pub(crate) helper: Helper,
    /// Whether `AiSupportSession` has taken it.
    taken: bool,
    pub(crate) hung_up: bool,
    pub(crate) replies: Vec<HelperCallReply>,
}

/// One remote support session, as `AiSupportSession` opened and used it.
pub(crate) struct RemoteSupportSessionRecord {
    helper_id: String,
    /// The state that the test set; `None` follows the timeline.
    pub(crate) set_state: Option<RemoteSupportSessionState>,
    pub(crate) started: Instant,
    pub(crate) microphone_settings: Vec<bool>,
    /// Whether the microphone opens, as the test set: it does unless the
    /// test says otherwise.
    pub(crate) microphone_available: bool,
    pub(crate) dropped: bool,
}

impl ScriptedHelperCallReceiver {
    pub fn new() -> Self {
        Self::default()
    }

    /// Each remote support session goes through `timeline` in real time, as a
    /// real one would: each state from its time after it opens, until
    /// `AiSupportSession` ends it.
    pub fn with_timeline(timeline: Vec<(Duration, RemoteSupportSessionState)>) -> Self {
        ScriptedHelperCallReceiver { timeline: timeline.into(), ..Self::default() }
    }

    /// A helper call of `helper` comes `delay` from now, in real time,
    /// as in the demo.
    pub fn schedule_helper_call(&self, delay: Duration, helper: Helper) {
        lock(&self.script).scheduled_helper_calls.push((Instant::now() + delay, helper));
    }

    /// A helper call of `helper` comes, which `AiSupportSession` takes at
    /// its next advance.
    pub fn receive_helper_call(&self, helper: Helper) {
        lock(&self.script).helper_calls.push(HelperCallRecord {
            helper,
            taken: false,
            hung_up: false,
            replies: Vec::new(),
        });
    }

    /// The helper of the last helper call hangs up.
    pub fn hang_up_helper_call(&self) {
        if let Some(helper_call_record) = lock(&self.script).helper_calls.last_mut() {
            helper_call_record.hung_up = true;
        }
    }

    /// What `AiSupportSession` replied to each helper call, in order.
    pub fn helper_call_replies(&self) -> Vec<Vec<HelperCallReply>> {
        lock(&self.script).helper_calls.iter().map(|helper_call_record| helper_call_record.replies.clone()).collect()
    }

    /// The state of the last remote support session opened, from now on.
    pub fn set_remote_support_session_state(&self, remote_support_session_state: RemoteSupportSessionState) {
        if let Some(remote_support_session_record) = lock(&self.script).remote_support_sessions.last_mut() {
            remote_support_session_record.set_state = Some(remote_support_session_state);
        }
    }

    /// Whether the microphone of the last remote support session opened
    /// opens, from now on.
    pub fn set_microphone_available(&self, microphone_available: bool) {
        if let Some(remote_support_session_record) = lock(&self.script).remote_support_sessions.last_mut() {
            remote_support_session_record.microphone_available = microphone_available;
        }
    }

    /// The helper's ID of each remote support session that answered a
    /// helper call, in order.
    pub fn opened_helper_ids(&self) -> Vec<String> {
        lock(&self.script)
            .remote_support_sessions
            .iter()
            .map(|remote_support_session_record| remote_support_session_record.helper_id.clone())
            .collect()
    }

    /// What `AiSupportSession` set the last remote support session's microphone
    /// to, in order.
    pub fn microphone_settings(&self) -> Vec<bool> {
        lock(&self.script)
            .remote_support_sessions
            .last()
            .map(|remote_support_session_record| remote_support_session_record.microphone_settings.clone())
            .unwrap_or_default()
    }

    /// How many remote support sessions `AiSupportSession` dropped, which ends
    /// them.
    pub fn dropped_remote_support_sessions(&self) -> usize {
        lock(&self.script)
            .remote_support_sessions
            .iter()
            .filter(|remote_support_session_record| remote_support_session_record.dropped)
            .count()
    }
}

impl HelperCallReceiver for ScriptedHelperCallReceiver {
    /// The helper calls that the test made, in order, then those of the
    /// schedule that are due.
    fn next_helper_call(&self) -> Option<Box<dyn HelperCall>> {
        let mut script = lock(&self.script);
        let now = Instant::now();
        if let Some(due_index) = script.scheduled_helper_calls.iter().position(|(due_at, _)| *due_at <= now) {
            let (_, helper) = script.scheduled_helper_calls.remove(due_index);
            drop(script);
            self.receive_helper_call(helper);
            script = lock(&self.script);
        }
        let helper_call_index = script.helper_calls.iter().position(|helper_call_record| !helper_call_record.taken)?;
        script.helper_calls[helper_call_index].taken = true;
        Some(Box::new(ScriptedHelperCall::new(self.clone(), helper_call_index)))
    }
}

impl ScriptedHelperCallReceiver {
    pub(crate) fn script(&self) -> &Arc<Mutex<Script>> {
        &self.script
    }

    /// Records the remote support session with the helper of `helper_id`
    /// that answers their helper call.
    pub(crate) fn open_remote_support_session(&self, helper_id: &str) -> Box<dyn RemoteSupportSession> {
        let mut script = lock(&self.script);
        script.remote_support_sessions.push(RemoteSupportSessionRecord {
            helper_id: helper_id.to_string(),
            set_state: None,
            started: Instant::now(),
            microphone_settings: Vec::new(),
            microphone_available: true,
            dropped: false,
        });
        let remote_support_session_index = script.remote_support_sessions.len() - 1;
        Box::new(ScriptedRemoteSupportSession::new(
            Arc::clone(&self.script),
            Arc::clone(&self.timeline),
            remote_support_session_index,
        ))
    }
}

pub(crate) fn lock(script: &Mutex<Script>) -> MutexGuard<'_, Script> {
    script.lock().unwrap_or_else(PoisonError::into_inner)
}
