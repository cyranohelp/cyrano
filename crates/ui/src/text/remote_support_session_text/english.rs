use super::RemoteSupportSessionText;

pub(crate) const ENGLISH: RemoteSupportSessionText = RemoteSupportSessionText {
    remote_support: "Remote support",
    not_connected_title: "I can't connect",
    not_connected_hint_template: "The network won't allow it. {name} can call you again in a little while.",
    sees_screen: "Sees your screen and hears you",
    ended_title: "Remote support session ended",
    ended_hint_template: "{name} no longer sees your screen.",
    end: "End",
    microphone_on: "Microphone on",
    microphone_off: "Microphone off",
    helper_call_title_template: "{name} is calling you",
    helper_call_hint_template: "If you answer, {name} sees your screen and you can talk.",
    missed_call_title_template: "{name} tried to reach you",
    missed_call_hint_template: "If you still need help, phone {name}.",
    decline: "Decline",
    answer: "Answer",
};
