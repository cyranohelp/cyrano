use cyrano_memory::{AiSupportSessionAge, AiSupportSessionEnding};

mod english;
mod french;
mod german;
mod italian;
mod lithuanian;
mod polish;
mod portuguese;
mod spanish;

pub(crate) use english::ENGLISH;
pub(crate) use french::FRENCH;
pub(crate) use german::GERMAN;
pub(crate) use italian::ITALIAN;
pub(crate) use lithuanian::LITHUANIAN;
pub(crate) use polish::POLISH;
pub(crate) use portuguese::PORTUGUESE;
pub(crate) use spanish::SPANISH;

/// The memory page: for how long the memory keeps each AI support session,
/// what it remembers, and forgetting everything.
pub(crate) struct MemoryPageText {
    pub(crate) title: &'static str,
    /// Under the title: what the memory is for, and where it is.
    pub(crate) description: &'static str,
    pub(crate) memory_period_label: &'static str,
    pub(crate) one_day: &'static str,
    pub(crate) seven_days: &'static str,
    pub(crate) thirty_days: &'static str,
    pub(crate) never: &'static str,
    pub(crate) contents_label: &'static str,
    /// In place of the remembered AI support sessions, when there are none.
    pub(crate) nothing_remembered: &'static str,
    pub(crate) forget_everything: &'static str,
    /// What forgetting everything does, asked in place before it does it.
    pub(crate) forget_question: &'static str,
    pub(crate) confirm_forget: &'static str,
    pub(crate) cancel: &'static str,
    pub(crate) load_problem: &'static str,
    pub(crate) forget_problem: &'static str,
    /// How long ago an AI support session started, before how it ended.
    pub(crate) ai_support_session_age: fn(AiSupportSessionAge) -> String,
    /// How an AI support session ended: done, not finished, and without
    /// Cyrano being able to help.
    pub(crate) ending_done: &'static str,
    pub(crate) ending_unfinished: &'static str,
    pub(crate) ending_could_not_help: &'static str,
    /// The marks that open and close what the user asked, in their own
    /// words.
    pub(crate) request_quotes: (&'static str, &'static str),
}

impl MemoryPageText {
    pub(crate) fn ending(&self, ai_support_session_ending: AiSupportSessionEnding) -> &'static str {
        match ai_support_session_ending {
            AiSupportSessionEnding::Done => self.ending_done,
            AiSupportSessionEnding::Unfinished => self.ending_unfinished,
            AiSupportSessionEnding::CouldNotHelp => self.ending_could_not_help,
        }
    }
}
