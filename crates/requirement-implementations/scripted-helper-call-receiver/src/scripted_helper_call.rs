use cyrano_ai_support_session::{Helper, HelperCall, RemoteSupportSession};

use crate::HelperCallReply;
use crate::ScriptedHelperCallReceiver;
use crate::scripted_helper_call_receiver::lock;

/// One helper call of `ScriptedHelperCallReceiver`, which records
/// what `AiSupportSession` replies to it.
pub(crate) struct ScriptedHelperCall {
    helper_call_receiver: ScriptedHelperCallReceiver,
    helper_call_index: usize,
}

impl ScriptedHelperCall {
    pub(crate) fn new(
        helper_call_receiver: ScriptedHelperCallReceiver,
        helper_call_index: usize,
    ) -> ScriptedHelperCall {
        ScriptedHelperCall { helper_call_receiver, helper_call_index }
    }

    fn record_reply(&self, helper_call_reply: HelperCallReply) {
        lock(self.helper_call_receiver.script()).helper_calls[self.helper_call_index].replies.push(helper_call_reply);
    }
}

impl HelperCall for ScriptedHelperCall {
    fn helper(&self) -> Helper {
        lock(self.helper_call_receiver.script()).helper_calls[self.helper_call_index].helper.clone()
    }

    fn hung_up(&self) -> bool {
        lock(self.helper_call_receiver.script()).helper_calls[self.helper_call_index].hung_up
    }

    fn ring(&self) {
        self.record_reply(HelperCallReply::Ringing);
    }

    fn decline(self: Box<Self>) {
        self.record_reply(HelperCallReply::Declined);
    }

    fn refuse_as_busy(self: Box<Self>) {
        self.record_reply(HelperCallReply::Busy);
    }

    fn report_not_answered(self: Box<Self>) {
        self.record_reply(HelperCallReply::NotAnswered);
    }

    fn answer(self: Box<Self>) -> Box<dyn RemoteSupportSession> {
        self.record_reply(HelperCallReply::Answered);
        let helper_id = self.helper().id;
        self.helper_call_receiver.open_remote_support_session(&helper_id)
    }
}
