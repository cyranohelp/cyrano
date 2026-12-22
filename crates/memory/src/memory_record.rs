use std::fs::{DirBuilder, OpenOptions};
use std::io::{ErrorKind, Write};
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::SystemTime;

use serde_json::json;

use crate::memory::{AI_SUPPORT_SESSION_FILE, CONVERSATION_FILE};
use crate::memory_generation::MemoryGeneration;
use crate::{AiSupportSessionEnding, Memory, RememberedAiSupportSession};

/// What the memory keeps of one AI support session: what the user asked,
/// how it ended and its last session summary, and its conversation, with
/// every screenshot, while the memory keeps conversations. Dropping it, once the
/// conversation and its queries in flight have let go of it, forgets the
/// expired memory records, on a thread of its own: the AI support session
/// must not wait.
pub struct MemoryRecord {
    memory: Memory,
    /// The record's directory, and the generation of the memory's that it
    /// writes into; none when the memory is off, or could not be made.
    record_directory: Option<(PathBuf, MemoryGeneration)>,
    /// Whether a write has made the record's directory, readable by the user
    /// alone. Only the first write makes it, and not the memory's: once the
    /// user has had the memory forget everything, the writes of an AI
    /// support session still running find no directory, and are dropped.
    directory_made: Mutex<bool>,
    /// What it has kept so far beside the conversation, which each change
    /// writes anew: held while writing, so that the changes of the queries'
    /// threads reach the file in their order.
    remembered_ai_support_session: Mutex<RememberedAiSupportSession>,
    /// Whether the AI support session has ended: the answer to a query still
    /// in flight then comes too late for the user to see it.
    ai_support_session_ended: AtomicBool,
}

impl MemoryRecord {
    /// The record of an AI support session that started at `started_at`.
    pub(crate) fn new(
        memory: Memory,
        record_directory: Option<(PathBuf, MemoryGeneration)>,
        started_at: SystemTime,
    ) -> Self {
        MemoryRecord {
            memory,
            record_directory,
            directory_made: Mutex::new(false),
            remembered_ai_support_session: Mutex::new(RememberedAiSupportSession::new(started_at)),
            ai_support_session_ended: AtomicBool::new(false),
        }
    }

    /// Appends a query and its answer, or none when the model refused, to
    /// the conversation, while the memory keeps conversations: otherwise it
    /// keeps nothing. A failure only goes to the standard error: remembering
    /// must not stop the AI support session.
    pub fn append_exchange(
        &self,
        instructions: &str,
        query_text: &str,
        screenshot_jpeg_base64: &str,
        answer_text: Option<&str>,
    ) {
        if !self.memory.keeps_conversations() {
            return;
        }
        let exchange = json!({
            "instructions": instructions,
            "query_text": query_text,
            "screenshot_jpeg_base64": screenshot_jpeg_base64,
            "answer_text": answer_text,
        });
        self.write("the query", |record_directory| append_line(record_directory, &exchange.to_string()));
    }

    /// Keeps `request`, which the user asked, in their own words, after
    /// those before. A failure only goes to the standard error, as for an
    /// exchange.
    pub fn keep_request(&self, request: &str) {
        self.keep("the request", |remembered_ai_support_session| {
            remembered_ai_support_session.requests.push(request.to_string());
        });
    }

    /// Keeps `ai_support_session_ending` in place of the one before: how the
    /// AI support session ends if it ends now. Once it has ended, it keeps
    /// unfinished instead: the answer that brings an ending then is one that
    /// the user never saw, as after a Cancel while the model looked. A
    /// failure only goes to the standard error, as for an exchange.
    pub fn keep_ending(&self, ai_support_session_ending: AiSupportSessionEnding) {
        let ai_support_session_ending = if self.ai_support_session_ended.load(Ordering::SeqCst) {
            AiSupportSessionEnding::Unfinished
        } else {
            ai_support_session_ending
        };
        self.keep("the ending", |remembered_ai_support_session| {
            remembered_ai_support_session.ending = Some(ai_support_session_ending);
        });
    }

    /// Tells the record that its AI support session has ended, while a query
    /// may still be in flight.
    pub fn note_ai_support_session_ended(&self) {
        self.ai_support_session_ended.store(true, Ordering::SeqCst);
    }

    /// Keeps `session_summary` in place of the one before. A failure only
    /// goes to the standard error, as for an exchange.
    pub fn keep_session_summary(&self, session_summary: &str) {
        self.keep("the session summary", |remembered_ai_support_session| {
            remembered_ai_support_session.session_summary = Some(session_summary.to_string());
        });
    }

    /// Changes what the record keeps beside the conversation with `change`,
    /// and writes its file anew.
    fn keep(&self, what: &str, change: impl FnOnce(&mut RememberedAiSupportSession)) {
        let mut remembered_ai_support_session =
            self.remembered_ai_support_session.lock().unwrap_or_else(PoisonError::into_inner);
        change(&mut remembered_ai_support_session);
        let file_text = remembered_ai_support_session.file_text();
        self.write(what, |record_directory| replace_ai_support_session_file(record_directory, &file_text));
    }

    /// Writes into the record's directory with `write_into`, which the first
    /// write makes, while the memory is still the generation it started in.
    /// A directory or a generation gone since, forgotten, drops the write.
    fn write(&self, what: &str, write_into: impl FnOnce(&Path) -> std::io::Result<()>) {
        let Some((record_directory, memory_generation)) = &self.record_directory else {
            return;
        };
        let describe = |error: std::io::Error| format!("{}: {error}", record_directory.display());
        let result = self
            .make_record_directory_once(record_directory, memory_generation)
            .and_then(|()| write_into(record_directory));
        match result {
            Ok(()) => {}
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => eprintln!("cyrano: the memory did not keep {what}: {}", describe(error)),
        }
    }
}

impl MemoryRecord {
    /// Makes the record's directory at its first write, in the memory's
    /// while it is still `memory_generation`: NotFound otherwise.
    fn make_record_directory_once(
        &self,
        record_directory: &Path,
        memory_generation: &MemoryGeneration,
    ) -> std::io::Result<()> {
        let mut directory_made = self.directory_made.lock().unwrap_or_else(PoisonError::into_inner);
        if *directory_made {
            return Ok(());
        }
        if MemoryGeneration::of(self.memory.directory())? != *memory_generation {
            return Err(std::io::Error::from(ErrorKind::NotFound));
        }
        create_record_directory(record_directory)?;
        *directory_made = true;
        Ok(())
    }
}

impl Drop for MemoryRecord {
    fn drop(&mut self) {
        self.memory.forget_expired_in_background();
    }
}

/// Makes `record_directory`, readable by the user alone, in the memory's,
/// which [`Memory::start_record`] made: none when it has gone since. On
/// Windows it takes the access list of the memory's directory, as
/// `MemoryGeneration::make` says.
fn create_record_directory(record_directory: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    return DirBuilder::new().mode(0o700).create(record_directory);
    #[cfg(not(unix))]
    return DirBuilder::new().create(record_directory);
}

/// Opens `file` to write, readable by the user alone, creating it. On
/// Windows it takes the access list of its directory.
fn open_private_file(file: &Path, open_options: &mut OpenOptions) -> std::io::Result<std::fs::File> {
    open_options.create(true);
    #[cfg(unix)]
    open_options.mode(0o600);
    open_options.open(file)
}

fn append_line(record_directory: &Path, line: &str) -> std::io::Result<()> {
    let mut file = open_private_file(&record_directory.join(CONVERSATION_FILE), OpenOptions::new().append(true))?;
    writeln!(file, "{line}")
}

/// Writes the file beside the old one, then renames it over it, so that a
/// reader never finds half of one.
fn replace_ai_support_session_file(record_directory: &Path, file_text: &str) -> std::io::Result<()> {
    let new_ai_support_session_file = record_directory.join(format!("{AI_SUPPORT_SESSION_FILE}.new"));
    let mut file = open_private_file(&new_ai_support_session_file, OpenOptions::new().write(true).truncate(true))?;
    file.write_all(file_text.as_bytes())?;
    std::fs::rename(&new_ai_support_session_file, record_directory.join(AI_SUPPORT_SESSION_FILE))
}

#[cfg(test)]
mod tests {
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;
    use std::time::{Duration, UNIX_EPOCH};

    use super::*;

    const WEEK: Option<Duration> = Some(Duration::from_secs(7 * 24 * 60 * 60));

    /// The time now, in the whole seconds that a record's name keeps.
    fn whole_seconds_now() -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs())
    }

    #[test]
    fn while_keeping_conversations_an_appended_exchange_is_a_line_of_the_conversation_file() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory_record =
            Memory::new(temporary_directory.path().to_path_buf(), WEEK, true).start_record(SystemTime::now());

        // Exercise
        memory_record.append_exchange("Guide the user.", "The user asked", "AAAA", Some("{}"));

        // Verify
        let conversation_file = memory_record.record_directory.clone().unwrap().0.join(CONVERSATION_FILE);
        let line: serde_json::Value =
            serde_json::from_str(std::fs::read_to_string(conversation_file).unwrap().trim()).unwrap();
        assert_eq!(
            line,
            json!({
                "instructions": "Guide the user.",
                "query_text": "The user asked",
                "screenshot_jpeg_base64": "AAAA",
                "answer_text": "{}",
            })
        );
    }

    #[test]
    fn without_keeping_conversations_an_appended_exchange_is_not_written() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory_record =
            Memory::new(temporary_directory.path().to_path_buf(), WEEK, false).start_record(SystemTime::now());

        // Exercise
        memory_record.append_exchange("Guide the user.", "The user asked", "AAAA", Some("{}"));

        // Verify
        let record_directory = memory_record.record_directory.clone().unwrap().0;
        assert!(!record_directory.join(CONVERSATION_FILE).exists());
    }

    #[test]
    fn without_keeping_conversations_a_record_still_keeps_its_session_summary() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory = Memory::new(temporary_directory.path().to_path_buf(), WEEK, false);
        let memory_record = memory.start_record(SystemTime::now());

        // Exercise
        memory_record.append_exchange("Guide the user.", "The user asked", "AAAA", Some("{}"));
        memory_record.keep_session_summary("Wanted to print the bill: it printed.");

        // Verify
        let remembered_ai_support_sessions = memory.ai_support_sessions(SystemTime::now()).unwrap();
        assert_eq!(
            remembered_ai_support_sessions[0].session_summary.as_deref(),
            Some("Wanted to print the bill: it printed.")
        );
    }

    #[test]
    fn a_new_session_summary_replaces_the_one_before() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory = Memory::new(temporary_directory.path().to_path_buf(), WEEK, true);
        let memory_record = memory.start_record(SystemTime::now());
        memory_record.keep_session_summary("Wants to print the bill.");

        // Exercise
        memory_record.keep_session_summary("Wanted to print the bill: it printed.");

        // Verify
        let remembered_ai_support_sessions = memory.ai_support_sessions(SystemTime::now()).unwrap();
        assert_eq!(
            remembered_ai_support_sessions[0].session_summary.as_deref(),
            Some("Wanted to print the bill: it printed.")
        );
    }

    #[test]
    fn a_new_request_is_kept_after_those_before() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory = Memory::new(temporary_directory.path().to_path_buf(), WEEK, false);
        let memory_record = memory.start_record(SystemTime::now());
        memory_record.keep_request("I want to print the bill");

        // Exercise
        memory_record.keep_request("And in colour?");

        // Verify
        let remembered_ai_support_sessions = memory.ai_support_sessions(SystemTime::now()).unwrap();
        assert_eq!(remembered_ai_support_sessions[0].requests, ["I want to print the bill", "And in colour?"]);
    }

    #[test]
    fn a_new_ending_replaces_the_one_before_and_leaves_the_rest() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory = Memory::new(temporary_directory.path().to_path_buf(), WEEK, false);
        let started_at = whole_seconds_now();
        let memory_record = memory.start_record(started_at);
        memory_record.keep_request("I want to print the bill");
        memory_record.keep_ending(AiSupportSessionEnding::Unfinished);
        memory_record.keep_session_summary("In Preview, you opened the print dialog.");

        // Exercise
        memory_record.keep_ending(AiSupportSessionEnding::Done);

        // Verify
        assert_eq!(
            memory.ai_support_sessions(started_at),
            Ok(vec![RememberedAiSupportSession {
                started_at,
                requests: vec!["I want to print the bill".to_string()],
                ending: Some(AiSupportSessionEnding::Done),
                session_summary: Some("In Preview, you opened the print dialog.".to_string()),
            }])
        );
    }

    #[test]
    fn an_ending_kept_after_the_ai_support_session_ended_is_unfinished() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory = Memory::new(temporary_directory.path().to_path_buf(), WEEK, false);
        let memory_record = memory.start_record(SystemTime::now());
        memory_record.keep_request("What does this message mean?");
        memory_record.note_ai_support_session_ended();

        // Exercise
        memory_record.keep_ending(AiSupportSessionEnding::Done);

        // Verify
        let remembered_ai_support_sessions = memory.ai_support_sessions(SystemTime::now()).unwrap();
        assert_eq!(remembered_ai_support_sessions[0].ending, Some(AiSupportSessionEnding::Unfinished));
    }

    #[test]
    fn an_ending_kept_before_the_ai_support_session_ended_stays() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory = Memory::new(temporary_directory.path().to_path_buf(), WEEK, false);
        let memory_record = memory.start_record(SystemTime::now());
        memory_record.keep_request("I want to print the bill");
        memory_record.keep_ending(AiSupportSessionEnding::Done);

        // Exercise
        memory_record.note_ai_support_session_ended();

        // Verify
        let remembered_ai_support_sessions = memory.ai_support_sessions(SystemTime::now()).unwrap();
        assert_eq!(remembered_ai_support_sessions[0].ending, Some(AiSupportSessionEnding::Done));
    }

    // Windows gives no file a mode: the access list of the user's Local
    // AppData keeps the record theirs.
    #[cfg(unix)]
    #[test]
    fn a_record_is_readable_by_the_user_alone() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory_record =
            Memory::new(temporary_directory.path().join("memory"), WEEK, true).start_record(SystemTime::now());

        // Exercise
        memory_record.append_exchange("Guide the user.", "The user asked", "AAAA", None);
        memory_record.keep_session_summary("Wants to print the bill.");

        // Verify
        let record_directory = memory_record.record_directory.clone().unwrap().0;
        let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!(
            [
                mode(&temporary_directory.path().join("memory")),
                mode(&record_directory),
                mode(&record_directory.join(CONVERSATION_FILE)),
                mode(&record_directory.join(AI_SUPPORT_SESSION_FILE)),
            ],
            [0o700, 0o700, 0o600, 0o600]
        );
    }

    #[test]
    fn a_write_after_forgetting_everything_is_dropped() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory = Memory::new(temporary_directory.path().join("memory"), WEEK, true);
        let memory_record = memory.start_record(SystemTime::now());
        memory_record.keep_session_summary("Wants to print the bill.");
        memory.forget_everything().unwrap();

        // Exercise
        memory_record.append_exchange("Guide the user.", "The user asked", "AAAA", None);
        memory_record.keep_session_summary("Printed the bill.");

        // Verify
        assert!(!temporary_directory.path().join("memory").exists());
    }

    #[test]
    fn a_first_write_after_forgetting_everything_is_dropped() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory = Memory::new(temporary_directory.path().join("memory"), WEEK, true);
        let memory_record = memory.start_record(SystemTime::now());
        memory.forget_everything().unwrap();

        // Exercise
        memory_record.append_exchange("Guide the user.", "The user asked", "AAAA", Some("{}"));
        memory_record.keep_session_summary("You printed the bill.");

        // Verify
        assert!(!temporary_directory.path().join("memory").exists());
    }

    #[test]
    fn a_record_started_before_forgetting_writes_nothing_into_the_memory_made_again() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory = Memory::new(temporary_directory.path().join("memory"), WEEK, true);
        let forgotten_memory_record = memory.start_record(SystemTime::now());
        memory.forget_everything().unwrap();
        let _new_memory_record = memory.start_record(SystemTime::now());

        // Exercise
        forgotten_memory_record.keep_session_summary("You printed the bill.");

        // Verify
        assert_eq!(memory.ai_support_sessions(SystemTime::now()), Ok(Vec::new()));
    }
}
