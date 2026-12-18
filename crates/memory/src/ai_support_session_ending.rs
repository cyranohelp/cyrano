/// How an AI support session stood when it ended, as its memory record
/// keeps it: with each answer, since the AI support session may end after any
/// of them, and once more when the user does the step that completes the
/// request, which no answer follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AiSupportSessionEnding {
    /// The request was done: the guidance model said so, or answered a
    /// question, or the user did the step that completes the request.
    Done,
    /// It ended at a step or during a wait, before the request was done, or
    /// before the answer to its last query came: the user cancelled or
    /// turned to something else, or something failed.
    Unfinished,
    /// The guidance model said that it could not help, or refused.
    CouldNotHelp,
}

impl AiSupportSessionEnding {
    /// Its name in a memory record's file.
    pub(crate) fn name(self) -> &'static str {
        match self {
            AiSupportSessionEnding::Done => "done",
            AiSupportSessionEnding::Unfinished => "unfinished",
            AiSupportSessionEnding::CouldNotHelp => "could_not_help",
        }
    }

    /// The ending of `name`, or none for another text.
    pub(crate) fn of_name(name: &str) -> Option<AiSupportSessionEnding> {
        [AiSupportSessionEnding::Done, AiSupportSessionEnding::Unfinished, AiSupportSessionEnding::CouldNotHelp]
            .into_iter()
            .find(|ai_support_session_ending| ai_support_session_ending.name() == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ending_is_read_back_from_its_name() {
        // Exercise
        let ai_support_session_ending = AiSupportSessionEnding::of_name(AiSupportSessionEnding::CouldNotHelp.name());

        // Verify
        assert_eq!(ai_support_session_ending, Some(AiSupportSessionEnding::CouldNotHelp));
    }

    #[test]
    fn another_text_names_no_ending() {
        // Exercise and verify
        assert_eq!(AiSupportSessionEnding::of_name("cancelled"), None);
    }
}
