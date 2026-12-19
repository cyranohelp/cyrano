use std::mem;

use crate::logic::{Activity, AiSupportSessionRecord, Context, state_of};
use crate::{Command, Language, Requirements, State};

/// The desktop app's logic, from its start until it quits: it runs one AI support session
/// after another. It receives commands, calls its requirements, and publishes
/// one state at a time. It never blocks: slow requirement calls are polled by
/// [`AiSupportSession::advance`].
pub struct AiSupportSession {
    context: Context,
    activity: Activity,
}

impl AiSupportSession {
    /// `language` is the desktop app's own: each AI support session speaks it until the
    /// guidance model writes in another, and from then on the language that
    /// the model last wrote in.
    /// `additional_instructions` are the user's own instructions, which the
    /// guidance model receives at the start of every conversation.
    /// `sound_effects` is whether the sound effects play: when they do not,
    /// listening starts at once, but the ringtone still plays.
    pub fn new(
        requirements: Requirements,
        language: Language,
        additional_instructions: String,
        sound_effects: bool,
    ) -> AiSupportSession {
        AiSupportSession {
            context: Context {
                requirements,
                language,
                additional_instructions,
                sound_effects,
                record: AiSupportSessionRecord::default(),
                panel_area: None,
                missed_call_helper: None,
                update_offer_hidden_until: None,
            },
            activity: Activity::Idle,
        }
    }

    pub fn handle(&mut self, command: Command) {
        self.activity = mem::take(&mut self.activity).handle(command, &mut self.context);
    }

    /// Does whatever is due now: takes the helper calls, polls the
    /// requirements and moves on when their time has come.
    pub fn advance(&mut self) {
        while let Some(helper_call) = self.context.requirements.helper_call_receiver.next_helper_call() {
            self.activity = mem::take(&mut self.activity).receive_helper_call(helper_call, &mut self.context);
        }
        self.activity = mem::take(&mut self.activity).advance(&mut self.context);
    }

    /// Takes over what `previous`, which this one replaces, keeps beyond its
    /// AI support sessions: how much longer the update offer stays hidden
    /// after "Later", which this one counts on its own clock.
    pub fn take_over_from(&mut self, previous: &AiSupportSession) {
        if let Some(update_offer_hidden_until) = previous.context.update_offer_hidden_until {
            let hidden_for = update_offer_hidden_until.saturating_sub(previous.context.now());
            self.context.update_offer_hidden_until = Some(self.context.now() + hidden_for);
        }
    }

    pub fn state(&self) -> State {
        state_of(&self.activity, &self.context)
    }
}
