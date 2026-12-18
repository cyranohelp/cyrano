use cyrano_ai_support_session::{Guidance, QueryReason};
use cyrano_memory::{AiSupportSessionEnding, MemoryRecord};

/// Keeps in `memory_record` what an answered query adds to it: the request
/// that the user asked in the query with `query_reason`, if any, how the AI
/// support session ends if it ends at `guidance`, and `session_summary`,
/// unless the model left it blank. A query is kept only once answered, so
/// that one sent again after a failure is kept once.
pub fn remember_answer(
    memory_record: &MemoryRecord,
    query_reason: &QueryReason,
    guidance: &Guidance,
    session_summary: Option<&str>,
) {
    match query_reason {
        QueryReason::Request { request, .. } | QueryReason::FollowUp(request) => {
            memory_record.keep_request(request.text());
        }
        // The model wrote an accepted suggested action's request: it is not
        // what the user asked, in their own words.
        QueryReason::SuggestedActionAccepted(_)
        | QueryReason::SuggestedActionStepOutcome { .. }
        | QueryReason::StepOutcome(_)
        | QueryReason::WaitOver
        | QueryReason::AnswerOutdated => {}
    }
    memory_record.keep_ending(match guidance {
        Guidance::Done { .. } | Guidance::Indication(_) => AiSupportSessionEnding::Done,
        Guidance::Step(_) | Guidance::Wait => AiSupportSessionEnding::Unfinished,
        Guidance::CannotHelp => AiSupportSessionEnding::CouldNotHelp,
    });
    if let Some(session_summary) = session_summary {
        memory_record.keep_session_summary(session_summary);
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, SystemTime};

    use cyrano_ai_support_session::{ManualStep, Request, Step, StepOutcome};
    use cyrano_memory::Memory;

    use super::*;

    const DAY: Duration = Duration::from_secs(24 * 60 * 60);

    #[test]
    fn the_answer_to_a_request_keeps_the_request_in_the_users_words() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory = Memory::new(temporary_directory.path().to_path_buf(), Some(DAY), false);
        let memory_record = memory.start_record(SystemTime::now());

        // Exercise
        remember_answer(
            &memory_record,
            &QueryReason::Request {
                request: Request::parse("Voglio stampare la bolletta").unwrap(),
                additional_instructions: String::new(),
            },
            &Guidance::Wait,
            None,
        );

        // Verify
        let remembered_ai_support_sessions = memory.ai_support_sessions(SystemTime::now()).unwrap();
        assert_eq!(remembered_ai_support_sessions[0].requests, ["Voglio stampare la bolletta"]);
    }

    #[test]
    fn the_answer_to_a_follow_up_keeps_it_after_the_request() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory = Memory::new(temporary_directory.path().to_path_buf(), Some(DAY), false);
        let memory_record = memory.start_record(SystemTime::now());
        memory_record.keep_request("Voglio stampare la bolletta");

        // Exercise
        remember_answer(
            &memory_record,
            &QueryReason::FollowUp(Request::parse("E a colori?").unwrap()),
            &Guidance::Wait,
            None,
        );

        // Verify
        let remembered_ai_support_sessions = memory.ai_support_sessions(SystemTime::now()).unwrap();
        assert_eq!(remembered_ai_support_sessions[0].requests, ["Voglio stampare la bolletta", "E a colori?"]);
    }

    #[test]
    fn the_answer_to_an_accepted_suggested_action_keeps_no_request() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory = Memory::new(temporary_directory.path().to_path_buf(), Some(DAY), false);
        let memory_record = memory.start_record(SystemTime::now());
        memory_record.keep_request("Perché non stampa?");

        // Exercise
        remember_answer(
            &memory_record,
            &QueryReason::SuggestedActionAccepted(Request::parse("Voglio far funzionare la stampante").unwrap()),
            &Guidance::Wait,
            None,
        );

        // Verify
        let remembered_ai_support_sessions = memory.ai_support_sessions(SystemTime::now()).unwrap();
        assert_eq!(remembered_ai_support_sessions[0].requests, ["Perché non stampa?"]);
    }

    #[test]
    fn an_answer_that_gives_a_step_keeps_the_ending_as_unfinished() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory = Memory::new(temporary_directory.path().to_path_buf(), Some(DAY), false);
        let memory_record = memory.start_record(SystemTime::now());
        memory_record.keep_request("Voglio stampare la bolletta");

        // Exercise
        remember_answer(
            &memory_record,
            &QueryReason::StepOutcome(StepOutcome::PressedNext),
            &Guidance::Step(Step::Manual(ManualStep {
                instruction: "Accendi la stampante.".to_string(),
                detail: None,
                recovery: false,
                completes_request: false,
                caution_level: None,
            })),
            None,
        );

        // Verify
        let remembered_ai_support_sessions = memory.ai_support_sessions(SystemTime::now()).unwrap();
        assert_eq!(remembered_ai_support_sessions[0].ending, Some(AiSupportSessionEnding::Unfinished));
    }

    #[test]
    fn an_answer_that_says_the_request_is_done_keeps_the_ending_as_done() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory = Memory::new(temporary_directory.path().to_path_buf(), Some(DAY), false);
        let memory_record = memory.start_record(SystemTime::now());
        memory_record.keep_request("Voglio stampare la bolletta");

        // Exercise
        remember_answer(
            &memory_record,
            &QueryReason::StepOutcome(StepOutcome::PressedNext),
            &Guidance::Done { message: None, announce: false },
            None,
        );

        // Verify
        let remembered_ai_support_sessions = memory.ai_support_sessions(SystemTime::now()).unwrap();
        assert_eq!(remembered_ai_support_sessions[0].ending, Some(AiSupportSessionEnding::Done));
    }

    #[test]
    fn an_answer_that_cannot_help_keeps_the_ending_as_could_not_help() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory = Memory::new(temporary_directory.path().to_path_buf(), Some(DAY), false);
        let memory_record = memory.start_record(SystemTime::now());
        memory_record.keep_request("Voglio stampare la bolletta");

        // Exercise
        remember_answer(&memory_record, &QueryReason::WaitOver, &Guidance::CannotHelp, None);

        // Verify
        let remembered_ai_support_sessions = memory.ai_support_sessions(SystemTime::now()).unwrap();
        assert_eq!(remembered_ai_support_sessions[0].ending, Some(AiSupportSessionEnding::CouldNotHelp));
    }

    #[test]
    fn an_answer_with_a_session_summary_keeps_it() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory = Memory::new(temporary_directory.path().to_path_buf(), Some(DAY), false);
        let memory_record = memory.start_record(SystemTime::now());

        // Exercise
        remember_answer(
            &memory_record,
            &QueryReason::WaitOver,
            &Guidance::Wait,
            Some("In Anteprima hai aperto la finestra di stampa."),
        );

        // Verify
        let remembered_ai_support_sessions = memory.ai_support_sessions(SystemTime::now()).unwrap();
        assert_eq!(
            remembered_ai_support_sessions[0].session_summary.as_deref(),
            Some("In Anteprima hai aperto la finestra di stampa.")
        );
    }
}
