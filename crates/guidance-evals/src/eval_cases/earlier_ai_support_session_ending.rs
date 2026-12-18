use cyrano_memory::AiSupportSessionEnding;
use serde::Deserialize;

/// How a case says that an earlier AI support session ended.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum EarlierAiSupportSessionEnding {
    Done,
    Unfinished,
    CouldNotHelp,
}

impl EarlierAiSupportSessionEnding {
    /// The ending as the memory keeps it.
    pub(crate) fn ai_support_session_ending(self) -> AiSupportSessionEnding {
        match self {
            EarlierAiSupportSessionEnding::Done => AiSupportSessionEnding::Done,
            EarlierAiSupportSessionEnding::Unfinished => AiSupportSessionEnding::Unfinished,
            EarlierAiSupportSessionEnding::CouldNotHelp => AiSupportSessionEnding::CouldNotHelp,
        }
    }
}
