use std::cmp::Reverse;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use uuid::Uuid;

use crate::memory_generation::MemoryGeneration;
use crate::{MemoryRecord, RememberedAiSupportSession, RememberedExchange};

/// The file of a memory record that holds what the user asked, how the AI
/// support session ended and its last session summary.
pub(crate) const AI_SUPPORT_SESSION_FILE: &str = "ai-support-session.json";
/// The file of a memory record that holds its conversation, one query and
/// its answer a line.
pub(crate) const CONVERSATION_FILE: &str = "conversation.jsonl";

/// What the desktop app remembers of the AI support sessions, in a
/// directory of the computer: a memory record each, a directory named
/// `<seconds since 1970>-<random>` after when its AI support session
/// started, which it keeps for the memory period. Only the user may read
/// them: a request, a session summary, and the screenshots of a kept
/// conversation, show private data.
#[derive(Clone, Debug)]
pub struct Memory {
    directory: PathBuf,
    /// None when the memory is off: it remembers nothing.
    memory_period: Option<Duration>,
    /// Whether each memory record also keeps its conversation, screenshots
    /// included, which only diagnosis and the evals read: otherwise a record
    /// keeps only what the user asked, how the AI support session ended and
    /// its session summary.
    keeps_conversations: bool,
}

impl Memory {
    pub fn new(directory: PathBuf, memory_period: Option<Duration>, keeps_conversations: bool) -> Memory {
        Memory { directory, memory_period, keeps_conversations }
    }

    /// The memory record of an AI support session that starts at
    /// `started_at`, which writes nothing while the memory is off. It makes
    /// the memory's directory, readable by the user alone, and the record's
    /// first write only the record's own in it: once the memory has been
    /// forgotten, an AI support session already started finds no directory
    /// to write in, and remembers nothing more. A failure only goes to the
    /// standard error: the record's writes then fail too.
    pub fn start_record(&self, started_at: SystemTime) -> MemoryRecord {
        let started_at_seconds = started_at.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        let started_at = UNIX_EPOCH + Duration::from_secs(started_at_seconds);
        if self.memory_period.is_none() {
            return MemoryRecord::new(self.clone(), None, started_at);
        }
        let memory_generation = match MemoryGeneration::make(&self.directory) {
            Ok(memory_generation) => memory_generation,
            Err(error) => {
                eprintln!("cyrano: the memory cannot be made: {}: {error}", self.directory.display());
                return MemoryRecord::new(self.clone(), None, started_at);
            }
        };
        let record_directory = self.directory.join(format!("{started_at_seconds}-{}", Uuid::new_v4()));
        MemoryRecord::new(self.clone(), Some((record_directory, memory_generation)), started_at)
    }

    /// The memory's directory, for its records to check its generation.
    pub(crate) fn directory(&self) -> &Path {
        &self.directory
    }

    /// Whether its memory records keep their conversations.
    pub(crate) fn keeps_conversations(&self) -> bool {
        self.keeps_conversations
    }

    /// Whether the memory holds any memory record, which tells anything or not,
    /// expired or not: whether there is anything to forget. A directory that
    /// cannot be read may hold some, so that it can still be forgotten.
    pub fn has_records(&self) -> bool {
        self.records().map_or(true, |records| !records.is_empty())
    }

    /// What the memory keeps, beside the conversations, of the AI support
    /// sessions that started within the memory period before `now`, newest
    /// first. A memory record that tells nothing, whose model never
    /// answered, is left out.
    pub fn ai_support_sessions(&self, now: SystemTime) -> Result<Vec<RememberedAiSupportSession>, String> {
        let Some(memory_period) = self.memory_period else {
            return Ok(Vec::new());
        };
        let mut remembered_ai_support_sessions = Vec::new();
        for (started_at, record_directory) in self.records()? {
            if is_expired(started_at, now, memory_period) {
                continue;
            }
            let ai_support_session_file = record_directory.join(AI_SUPPORT_SESSION_FILE);
            let describe = |error: String| format!("{}: {error}", ai_support_session_file.display());
            let file_text = match std::fs::read_to_string(&ai_support_session_file) {
                Ok(file_text) => file_text,
                Err(error) if error.kind() == ErrorKind::NotFound => continue,
                Err(error) => return Err(describe(error.to_string())),
            };
            let remembered_ai_support_session =
                RememberedAiSupportSession::of_file_text(started_at, &file_text).map_err(describe)?;
            if !remembered_ai_support_session.tells_nothing() {
                remembered_ai_support_sessions.push(remembered_ai_support_session);
            }
        }
        remembered_ai_support_sessions
            .sort_by_key(|remembered_ai_support_session| Reverse(remembered_ai_support_session.started_at));
        Ok(remembered_ai_support_sessions)
    }

    /// Forgets every memory record, its kept conversation included, at
    /// once: the directory is first renamed away, so that a record writing
    /// meanwhile finds it gone at once, rather than leaving a record behind.
    pub fn forget_everything(&self) -> Result<(), String> {
        let directory_name = self.directory.file_name().and_then(|name| name.to_str()).unwrap_or("memory");
        let forgotten_directory =
            self.directory.with_file_name(format!("{directory_name}.forgotten-{}", Uuid::new_v4()));
        match std::fs::rename(&self.directory, &forgotten_directory) {
            Ok(()) => {}
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(format!("{}: {error}", self.directory.display())),
        }
        std::fs::remove_dir_all(&forgotten_directory)
            .map_err(|error| format!("{}: {error}", forgotten_directory.display()))
    }

    /// Forgets the expired memory records on a thread of its own, so that
    /// the caller does not wait: when the desktop app starts, and after each
    /// AI support session. A failure only goes to the standard error.
    pub fn forget_expired_in_background(&self) {
        let memory = self.clone();
        thread::spawn(move || {
            if let Err(error) = memory.forget_expired(SystemTime::now()) {
                eprintln!("cyrano: the memory did not forget what expired: {error}");
            }
        });
    }

    /// Forgets every memory record whose AI support session started more
    /// than the memory period before `now`: every one when the memory is off.
    /// While the memory keeps no conversations, it also forgets the
    /// conversation of every other record, which an AI support session wrote
    /// while it kept them, and leaves the rest of it. A record or a
    /// conversation already gone counts as forgotten, and one that cannot be
    /// forgotten does not keep the others.
    pub fn forget_expired(&self, now: SystemTime) -> Result<(), String> {
        let Some(memory_period) = self.memory_period else {
            return self.forget_everything();
        };
        let mut problems = Vec::new();
        for (started_at, record_directory) in self.records()? {
            let forgotten = if is_expired(started_at, now, memory_period) {
                std::fs::remove_dir_all(&record_directory)
            } else if !self.keeps_conversations {
                std::fs::remove_file(record_directory.join(CONVERSATION_FILE))
            } else {
                continue;
            };
            match forgotten {
                Ok(()) => {}
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(error) => problems.push(format!("{}: {error}", record_directory.display())),
            }
        }
        if problems.is_empty() { Ok(()) } else { Err(problems.join("; ")) }
    }

    /// The last exchange of the newest memory record whose AI support
    /// session started at or after `started_since`, if any: for the evals,
    /// whose memory keeps conversations, to grade each answer's session
    /// summary. None while the memory keeps no conversations.
    pub fn last_exchange(&self, started_since: SystemTime) -> Result<Option<RememberedExchange>, String> {
        let started_since_seconds = started_since.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        let started_since = UNIX_EPOCH + Duration::from_secs(started_since_seconds);
        let newest_record = self
            .records()?
            .into_iter()
            .filter(|(started_at, _)| *started_at >= started_since)
            .max_by_key(|(started_at, _)| *started_at);
        let Some((_, record_directory)) = newest_record else {
            return Ok(None);
        };
        let conversation_file = record_directory.join(CONVERSATION_FILE);
        let conversation = match std::fs::read_to_string(&conversation_file) {
            Ok(conversation) => conversation,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(format!("{}: {error}", conversation_file.display())),
        };
        let Some(last_line) = conversation.lines().rev().find(|line| !line.trim().is_empty()) else {
            return Ok(None);
        };
        let exchange: serde_json::Value =
            serde_json::from_str(last_line).map_err(|error| format!("{}: {error}", conversation_file.display()))?;
        Ok(Some(RememberedExchange {
            query_text: exchange["query_text"].as_str().unwrap_or_default().to_string(),
            answer_text: exchange["answer_text"].as_str().map(str::to_string),
        }))
    }

    /// Every memory record, with when its AI support session started. An
    /// entry of another name is no record, and is left alone.
    fn records(&self) -> Result<Vec<(SystemTime, PathBuf)>, String> {
        let describe = |error: std::io::Error| format!("{}: {error}", self.directory.display());
        let entries = match std::fs::read_dir(&self.directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(describe(error)),
        };
        let mut records = Vec::new();
        for entry in entries {
            let entry = entry.map_err(describe)?;
            let started_at_seconds = entry
                .file_name()
                .to_str()
                .and_then(|name| name.split_once('-'))
                .and_then(|(started_at_seconds, _)| started_at_seconds.parse::<u64>().ok());
            if let Some(started_at_seconds) = started_at_seconds {
                records.push((UNIX_EPOCH + Duration::from_secs(started_at_seconds), entry.path()));
            }
        }
        Ok(records)
    }
}

/// Whether an AI support session that started at `started_at` is older
/// than `memory_period` at `now`.
fn is_expired(started_at: SystemTime, now: SystemTime, memory_period: Duration) -> bool {
    now.duration_since(started_at).unwrap_or_default() > memory_period
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: Duration = Duration::from_secs(24 * 60 * 60);

    /// The time now, in the whole seconds that a record's name keeps. Near
    /// the real time, since a dropped record forgets what expired by it.
    fn whole_seconds_now() -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs())
    }

    #[test]
    fn a_kept_session_summary_is_remembered() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory = Memory::new(temporary_directory.path().to_path_buf(), Some(7 * DAY), false);
        let started_at = whole_seconds_now();

        // Exercise
        let memory_record = memory.start_record(started_at);
        memory_record.keep_session_summary("Wanted to print the bill: it printed.");

        // Verify
        assert_eq!(
            memory.ai_support_sessions(started_at + Duration::from_secs(60)),
            Ok(vec![RememberedAiSupportSession {
                started_at,
                requests: Vec::new(),
                ending: None,
                session_summary: Some("Wanted to print the bill: it printed.".to_string()),
            }])
        );
    }

    #[test]
    fn the_remembered_ai_support_sessions_come_newest_first() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory = Memory::new(temporary_directory.path().to_path_buf(), Some(7 * DAY), false);
        let now = whole_seconds_now();
        let older_memory_record = memory.start_record(now - 3 * DAY);
        older_memory_record.keep_session_summary("Enlarged the text.");
        let newer_memory_record = memory.start_record(now - DAY);
        newer_memory_record.keep_session_summary("Printed the bill.");

        // Exercise
        let remembered_ai_support_sessions = memory.ai_support_sessions(now).unwrap();

        // Verify
        let session_summaries: Vec<Option<&str>> = remembered_ai_support_sessions
            .iter()
            .map(|remembered_ai_support_session| remembered_ai_support_session.session_summary.as_deref())
            .collect();
        assert_eq!(session_summaries, [Some("Printed the bill."), Some("Enlarged the text.")]);
    }

    #[test]
    fn an_ai_support_session_older_than_the_memory_period_is_left_out() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory = Memory::new(temporary_directory.path().to_path_buf(), Some(DAY), false);
        let now = whole_seconds_now();
        let memory_record = memory.start_record(now - 2 * DAY);
        memory_record.keep_session_summary("Printed the bill.");

        // Exercise
        let remembered_ai_support_sessions = memory.ai_support_sessions(now);

        // Verify
        assert_eq!(remembered_ai_support_sessions, Ok(Vec::new()));
    }

    #[test]
    fn a_record_with_neither_a_request_nor_a_session_summary_is_left_out() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory = Memory::new(temporary_directory.path().to_path_buf(), Some(DAY), true);
        let now = whole_seconds_now();
        let memory_record = memory.start_record(now);
        memory_record.append_exchange("Guide the user.", "The user asked", "AAAA", None);

        // Exercise
        let remembered_ai_support_sessions = memory.ai_support_sessions(now);

        // Verify
        assert_eq!(remembered_ai_support_sessions, Ok(Vec::new()));
    }

    #[test]
    fn a_record_with_a_request_and_no_session_summary_is_remembered() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory = Memory::new(temporary_directory.path().to_path_buf(), Some(DAY), false);
        let now = whole_seconds_now();
        let memory_record = memory.start_record(now);
        memory_record.keep_request("I want to print the bill");

        // Exercise
        let remembered_ai_support_sessions = memory.ai_support_sessions(now);

        // Verify
        assert_eq!(
            remembered_ai_support_sessions,
            Ok(vec![RememberedAiSupportSession {
                started_at: now,
                requests: vec!["I want to print the bill".to_string()],
                ending: None,
                session_summary: None,
            }])
        );
    }

    #[test]
    fn with_the_memory_off_a_record_writes_nothing() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory = Memory::new(temporary_directory.path().join("memory"), None, true);

        // Exercise
        let memory_record = memory.start_record(SystemTime::now());
        memory_record.append_exchange("Guide the user.", "The user asked", "AAAA", Some("{}"));
        memory_record.keep_session_summary("Printed the bill.");

        // Verify
        assert!(!temporary_directory.path().join("memory").exists());
    }

    #[test]
    fn a_record_younger_than_the_memory_period_is_kept() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory = Memory::new(temporary_directory.path().to_path_buf(), Some(7 * DAY), false);
        let now = whole_seconds_now();
        let memory_record = memory.start_record(now - 6 * DAY);
        memory_record.keep_session_summary("Printed the bill.");

        // Exercise
        memory.forget_expired(now).unwrap();

        // Verify
        assert_eq!(memory.records().unwrap().len(), 1);
    }

    #[test]
    fn a_record_older_than_the_memory_period_is_forgotten() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory = Memory::new(temporary_directory.path().to_path_buf(), Some(7 * DAY), false);
        let now = whole_seconds_now();
        let memory_record = memory.start_record(now - 8 * DAY);
        memory_record.keep_session_summary("Printed the bill.");

        // Exercise
        memory.forget_expired(now).unwrap();

        // Verify
        assert_eq!(memory.records().unwrap().len(), 0);
    }

    #[test]
    fn forgetting_what_expired_without_keeping_conversations_forgets_a_conversation_within_the_memory_period() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let now = whole_seconds_now();
        let memory_record =
            Memory::new(temporary_directory.path().to_path_buf(), Some(7 * DAY), true).start_record(now - DAY);
        memory_record.append_exchange("Guide the user.", "The user asked", "AAAA", Some("{}"));
        memory_record.keep_session_summary("Printed the bill.");
        let memory = Memory::new(temporary_directory.path().to_path_buf(), Some(7 * DAY), false);

        // Exercise
        memory.forget_expired(now).unwrap();

        // Verify
        let (_, record_directory) = memory.records().unwrap().remove(0);
        assert!(!record_directory.join(CONVERSATION_FILE).exists());
    }

    #[test]
    fn forgetting_what_expired_without_keeping_conversations_leaves_a_session_summary_within_the_memory_period() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let now = whole_seconds_now();
        let memory_record =
            Memory::new(temporary_directory.path().to_path_buf(), Some(7 * DAY), true).start_record(now - DAY);
        memory_record.append_exchange("Guide the user.", "The user asked", "AAAA", Some("{}"));
        memory_record.keep_session_summary("Printed the bill.");
        let memory = Memory::new(temporary_directory.path().to_path_buf(), Some(7 * DAY), false);

        // Exercise
        memory.forget_expired(now).unwrap();

        // Verify
        assert_eq!(
            memory.ai_support_sessions(now),
            Ok(vec![RememberedAiSupportSession {
                started_at: now - DAY,
                requests: Vec::new(),
                ending: None,
                session_summary: Some("Printed the bill.".to_string()),
            }])
        );
    }

    #[test]
    fn forgetting_what_expired_while_keeping_conversations_leaves_a_conversation_within_the_memory_period() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory = Memory::new(temporary_directory.path().to_path_buf(), Some(7 * DAY), true);
        let now = whole_seconds_now();
        let memory_record = memory.start_record(now - DAY);
        memory_record.append_exchange("Guide the user.", "The user asked", "AAAA", Some("{}"));

        // Exercise
        memory.forget_expired(now).unwrap();

        // Verify
        assert_eq!(
            memory.last_exchange(now - DAY),
            Ok(Some(RememberedExchange {
                query_text: "The user asked".to_string(),
                answer_text: Some("{}".to_string())
            }))
        );
    }

    #[test]
    fn turning_the_memory_off_forgets_every_record() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory_directory = temporary_directory.path().join("memory");
        let now = SystemTime::now();
        let memory_record = Memory::new(memory_directory.clone(), Some(7 * DAY), false).start_record(now);
        memory_record.keep_session_summary("Printed.");

        // Exercise
        Memory::new(memory_directory.clone(), None, false).forget_expired(now).unwrap();

        // Verify
        assert!(!memory_directory.exists());
    }

    #[test]
    fn forgetting_everything_forgets_every_record() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory = Memory::new(temporary_directory.path().join("memory"), Some(30 * DAY), false);
        let now = SystemTime::now();
        let memory_record = memory.start_record(now);
        memory_record.keep_session_summary("Printed the bill.");

        // Exercise
        memory.forget_everything().unwrap();

        // Verify
        assert_eq!(memory.ai_support_sessions(now), Ok(Vec::new()));
    }

    #[test]
    fn a_missing_directory_remembers_nothing() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory = Memory::new(temporary_directory.path().join("memory"), Some(7 * DAY), false);

        // Exercise and verify
        assert_eq!(memory.ai_support_sessions(SystemTime::now()), Ok(Vec::new()));
    }

    #[test]
    fn a_missing_directory_has_nothing_to_forget() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory = Memory::new(temporary_directory.path().join("memory"), Some(7 * DAY), false);

        // Exercise and verify
        assert_eq!(memory.forget_expired(SystemTime::now()), Ok(()));
    }

    #[test]
    fn the_last_exchange_of_the_newest_record_is_read_back() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory = Memory::new(temporary_directory.path().to_path_buf(), Some(DAY), true);
        let now = whole_seconds_now();
        let memory_record = memory.start_record(now);
        memory_record.append_exchange("Guide the user.", "The user asked", "AAAA", Some("{}"));
        memory_record.append_exchange("Guide the user.", "The step was done", "BBBB", None);

        // Exercise
        let last_exchange = memory.last_exchange(now);

        // Verify
        assert_eq!(
            last_exchange,
            Ok(Some(RememberedExchange { query_text: "The step was done".to_string(), answer_text: None }))
        );
    }

    #[test]
    fn a_record_without_a_session_summary_is_still_something_to_forget() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory = Memory::new(temporary_directory.path().to_path_buf(), Some(DAY), true);
        let memory_record = memory.start_record(SystemTime::now());

        // Exercise
        memory_record.append_exchange("Guide the user.", "The user asked", "AAAA", None);

        // Verify
        assert!(memory.has_records());
    }
}
