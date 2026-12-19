use std::time::{Duration, SystemTime};

use cyrano_memory::Memory;
use uuid::Uuid;

use crate::eval_cases::EvalCase;

/// The longest memory period, for which the memory of a case keeps its
/// earlier AI support sessions.
const CASE_MEMORY_PERIOD: Duration = Duration::from_secs(30 * 24 * 60 * 60);

/// A memory of its own for one vote of `eval_case`, which holds the case's
/// earlier AI support sessions, as long before `conversations_started_at` as each says.
pub(crate) fn case_memory(eval_case: &EvalCase, conversations_started_at: SystemTime) -> Memory {
    let memory_directory = std::env::temp_dir().join("cyrano-guidance-evals-memory").join(Uuid::new_v4().to_string());
    // It keeps the conversations, whose last exchange holds the session
    // summary that each turn grades.
    let memory = Memory::new(memory_directory, Some(CASE_MEMORY_PERIOD), true);
    for earlier_ai_support_session in &eval_case.earlier_ai_support_sessions {
        let started_at = conversations_started_at - Duration::from_secs(earlier_ai_support_session.hours_ago * 60 * 60);
        let memory_record = memory.start_record(started_at);
        for request in &earlier_ai_support_session.requests {
            memory_record.keep_request(request);
        }
        memory_record.keep_ending(earlier_ai_support_session.ending.ai_support_session_ending());
        memory_record.keep_session_summary(&earlier_ai_support_session.session_summary);
    }
    memory
}
