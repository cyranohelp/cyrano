use std::path::Path;
use std::time::SystemTime;

use cyrano_configuration::{ConfigurationDirectory, MemoryPeriod};
use cyrano_memory::{Memory, RememberedAiSupportSession};

/// What the memory page shows of the memory: read when the page shows, when
/// the window regains the focus, as an AI support session may have added to
/// it, and after each save, which may change the memory period; forgotten at
/// once when the user confirms, without the save bar.
pub(crate) struct MemoryState {
    memory: Memory,
    /// Newest first, as of when they were read, or why they could not be.
    pub(crate) remembered_ai_support_sessions: Result<Vec<RememberedAiSupportSession>, String>,
    /// Whether the memory holds anything to forget, a record that tells
    /// nothing or one expired and not yet forgotten included.
    pub(crate) has_records: bool,
    /// When they were read, from which their ages count.
    pub(crate) read_at: SystemTime,
    /// Whether the page asks, in place, to confirm forgetting everything.
    pub(crate) asking_to_forget: bool,
    pub(crate) forget_failed: bool,
}

impl MemoryState {
    /// The memory of the configuration directory of `home`, as it keeps
    /// AI support sessions for `memory_period`, their conversations too if
    /// `memory_keeps_conversations`.
    pub(crate) fn read(home: &Path, memory_period: MemoryPeriod, memory_keeps_conversations: bool) -> MemoryState {
        let memory = Memory::new(
            ConfigurationDirectory::of_home(home).memory_directory(),
            memory_period.duration(),
            memory_keeps_conversations,
        );
        let read_at = SystemTime::now();
        let remembered_ai_support_sessions = memory.ai_support_sessions(read_at);
        if let Err(problem) = &remembered_ai_support_sessions {
            eprintln!("cyrano: the settings: {problem}");
        }
        let has_records = memory.has_records();
        MemoryState {
            memory,
            remembered_ai_support_sessions,
            has_records,
            read_at,
            asking_to_forget: false,
            forget_failed: false,
        }
    }

    /// The memory as `memory_period` and `memory_keeps_conversations`, just
    /// saved, keep it: what the period expires, and the conversations it no
    /// longer keeps, are forgotten at once, here, so that the page never
    /// shows a memory emptier than the one on the computer until the desktop
    /// app reloads the configuration.
    pub(crate) fn forget_expired_and_read(
        home: &Path,
        memory_period: MemoryPeriod,
        memory_keeps_conversations: bool,
    ) -> MemoryState {
        let memory = Memory::new(
            ConfigurationDirectory::of_home(home).memory_directory(),
            memory_period.duration(),
            memory_keeps_conversations,
        );
        let forgotten = memory.forget_expired(SystemTime::now());
        if let Err(problem) = &forgotten {
            eprintln!("cyrano: the settings: {problem}");
        }
        MemoryState {
            forget_failed: forgotten.is_err(),
            ..MemoryState::read(home, memory_period, memory_keeps_conversations)
        }
    }

    /// Forgets every memory record, its kept conversation included.
    pub(crate) fn forget_everything(&mut self) {
        self.asking_to_forget = false;
        match self.memory.forget_everything() {
            Ok(()) => {
                self.remembered_ai_support_sessions = Ok(Vec::new());
                self.has_records = false;
                self.forget_failed = false;
            }
            Err(problem) => {
                eprintln!("cyrano: the settings: {problem}");
                // Some may have gone, or all: the page shows what is left.
                self.read_at = SystemTime::now();
                self.remembered_ai_support_sessions = self.memory.ai_support_sessions(self.read_at);
                self.has_records = self.memory.has_records();
                self.forget_failed = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forgetting_everything_leaves_nothing_to_show() {
        // Setup SUT
        let home = tempfile::tempdir().unwrap();
        let memory = Memory::new(
            ConfigurationDirectory::of_home(home.path()).memory_directory(),
            MemoryPeriod::SevenDays.duration(),
            false,
        );
        let memory_record = memory.start_record(SystemTime::now());
        memory_record.keep_session_summary("Printed the bill.");
        let mut memory_state = MemoryState::read(home.path(), MemoryPeriod::SevenDays, false);

        // Exercise
        memory_state.forget_everything();

        // Verify
        assert_eq!(
            MemoryState::read(home.path(), MemoryPeriod::SevenDays, false).remembered_ai_support_sessions,
            Ok(Vec::new())
        );
    }

    #[test]
    fn saving_never_as_the_memory_period_forgets_every_record() {
        // Setup SUT
        let home = tempfile::tempdir().unwrap();
        let memory_directory = ConfigurationDirectory::of_home(home.path()).memory_directory();
        let memory = Memory::new(memory_directory.clone(), MemoryPeriod::SevenDays.duration(), false);
        let memory_record = memory.start_record(SystemTime::now());
        memory_record.keep_session_summary("You printed the bill.");

        // Exercise
        MemoryState::forget_expired_and_read(home.path(), MemoryPeriod::Never, false);

        // Verify
        assert!(!memory_directory.exists());
    }

    #[test]
    fn the_remembered_ai_support_sessions_are_read_when_the_window_opens() {
        // Setup SUT
        let home = tempfile::tempdir().unwrap();
        let memory = Memory::new(
            ConfigurationDirectory::of_home(home.path()).memory_directory(),
            MemoryPeriod::SevenDays.duration(),
            false,
        );
        let memory_record = memory.start_record(SystemTime::now());
        memory_record.keep_session_summary("Printed the bill.");

        // Exercise
        let memory_state = MemoryState::read(home.path(), MemoryPeriod::SevenDays, false);

        // Verify
        let session_summaries: Vec<Option<String>> = memory_state
            .remembered_ai_support_sessions
            .unwrap()
            .into_iter()
            .map(|remembered_ai_support_session| remembered_ai_support_session.session_summary)
            .collect();
        assert_eq!(session_summaries, [Some("Printed the bill.".to_string())]);
    }
}
