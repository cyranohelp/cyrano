use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::process::Stdio;
use std::sync::{Mutex, OnceLock, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use cyrano_configuration::ConfigurationDirectory;

use crate::diagnostics::log_panics::log_panics;

/// Past this size the log stops growing, and says so once: a loop that writes
/// the same line would otherwise fill the disk.
const MAXIMUM_LOG_SIZE: u64 = 20 * 1024 * 1024;

static LOG_FILE: OnceLock<Mutex<LogFile>> = OnceLock::new();
/// The thread that reads the pipe in place of the standard error.
static LOG_THREAD: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);
/// How long the end of the process waits for the log to write what is left.
const FINISH_WITHIN: Duration = Duration::from_secs(1);

/// The running desktop app's log, `cyrano.log` of the configuration directory:
/// every line that it writes to the standard error, each after the
/// UTC time it was written at, and still to the standard error, as it was. The log of
/// the desktop app that ran before is kept beside it. It holds what the
/// desktop app did and what failed, never what the user said or showed,
/// unless the environment asks for whole states, as the smoke test does.
pub(crate) struct LogFile {
    file: File,
    written_bytes: u64,
    /// The standard error as it was before the log took its place.
    original_standard_error: File,
}

impl LogFile {
    /// Starts the log: from now on, what this process writes to the standard
    /// error goes through it, and so do panics, until `finish`. A log that
    /// cannot start leaves the standard error as it was, and says why there.
    pub(crate) fn start(configuration_directory: &ConfigurationDirectory) {
        if let Err(message) = LogFile::start_with_errors(configuration_directory) {
            eprintln!("cyrano: {message}");
        }
    }

    fn start_with_errors(configuration_directory: &ConfigurationDirectory) -> Result<(), String> {
        let describe = |error: std::io::Error| format!("the log: {error}");
        let log_path = configuration_directory.log_file();
        if let Some(log_directory) = log_path.parent() {
            std::fs::create_dir_all(log_directory).map_err(describe)?;
        }
        // A first run has no previous log.
        let _ = std::fs::rename(&log_path, configuration_directory.previous_log_file());
        let file = File::create(&log_path).map_err(describe)?;
        let (pipe_reader, pipe_writer) = std::io::pipe().map_err(describe)?;
        // SAFETY: `dup` returns a new descriptor, or -1, checked before it is owned.
        let original_standard_error_descriptor = unsafe { libc::dup(libc::STDERR_FILENO) };
        if original_standard_error_descriptor < 0 {
            return Err(describe(std::io::Error::last_os_error()));
        }
        // SAFETY: the descriptor was just duplicated and nothing else owns it.
        let original_standard_error = File::from(unsafe { OwnedFd::from_raw_fd(original_standard_error_descriptor) });
        let log_file = LogFile { file, written_bytes: 0, original_standard_error };
        if LOG_FILE.set(Mutex::new(log_file)).is_err() {
            return Err("the log was already started".to_string());
        }
        // SAFETY: both descriptors are open; `dup2` replaces the standard
        // error with the pipe, which the thread below reads.
        if unsafe { libc::dup2(pipe_writer.as_raw_fd(), libc::STDERR_FILENO) } < 0 {
            return Err(describe(std::io::Error::last_os_error()));
        }
        drop(pipe_writer);
        let log_thread = thread::Builder::new()
            .name("log".to_string())
            .spawn(move || {
                for line in BufReader::new(pipe_reader).split(b'\n').map_while(Result::ok) {
                    LogFile::write(&String::from_utf8_lossy(&line));
                }
            })
            .map_err(describe)?;
        *LOG_THREAD.lock().unwrap_or_else(PoisonError::into_inner) = Some(log_thread);
        log_panics();
        eprintln!("cyrano: Cyrano {} starts", env!("CARGO_PKG_VERSION"));
        Ok(())
    }

    /// Puts the standard error back, and waits, for a moment at most, until
    /// the log has written what was written to it: the process may end right
    /// after, with the thread that reads it. Without a log, it does nothing.
    pub(crate) fn finish() {
        let Some(log_file) = LOG_FILE.get() else {
            return;
        };
        let original_standard_error_descriptor =
            log_file.lock().unwrap_or_else(PoisonError::into_inner).original_standard_error.as_raw_fd();
        // SAFETY: both descriptors are open; replacing the standard error
        // closes the pipe's last writer, as the processes started meanwhile
        // were given the original one, and the thread then reads its end.
        unsafe { libc::dup2(original_standard_error_descriptor, libc::STDERR_FILENO) };
        let Some(log_thread) = LOG_THREAD.lock().unwrap_or_else(PoisonError::into_inner).take() else {
            return;
        };
        let deadline = Instant::now() + FINISH_WITHIN;
        while !log_thread.is_finished() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(5));
        }
        if log_thread.is_finished() {
            let _ = log_thread.join();
        }
    }

    /// The standard error for a process that the desktop app starts: the
    /// original one, not the pipe of the log, whose reader ends with this
    /// process, while the settings window or the setup wizard may still be
    /// open and write. Their lines are not in the log.
    pub(crate) fn standard_error_for_child() -> Stdio {
        LOG_FILE
            .get()
            .and_then(|log_file| {
                log_file.lock().unwrap_or_else(PoisonError::into_inner).original_standard_error.try_clone().ok()
            })
            .map_or_else(Stdio::inherit, Stdio::from)
    }

    /// Writes `line` to the log at once, or to the standard error when the
    /// log has not started. The panic hook calls it, so that a panic is in
    /// the log even when the process ends right after.
    pub(crate) fn write(line: &str) {
        match LOG_FILE.get() {
            Some(log_file) => log_file.lock().unwrap_or_else(PoisonError::into_inner).write_line(line),
            None => eprintln!("{line}"),
        }
    }

    fn write_line(&mut self, line: &str) {
        // Failed writes are dropped: there is nowhere left to tell them.
        let _ = self.original_standard_error.write_all(format!("{line}\n").as_bytes());
        let timestamped_line = format!("{} {line}\n", utc_time(SystemTime::now()));
        if self.written_bytes >= MAXIMUM_LOG_SIZE {
            return;
        }
        self.written_bytes += timestamped_line.len() as u64;
        let _ = self.file.write_all(timestamped_line.as_bytes());
        if self.written_bytes >= MAXIMUM_LOG_SIZE {
            let _ = self.file.write_all(b"cyrano: the log is full and stops here\n");
        }
    }
}

/// `time` as `2026-12-14 09:41:07.123Z`.
fn utc_time(time: SystemTime) -> String {
    let since_epoch = time.duration_since(UNIX_EPOCH).unwrap_or_default();
    let seconds = since_epoch.as_secs();
    let (year, month, day) = civil_date(seconds / 86_400);
    let seconds_of_day = seconds % 86_400;
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02}.{:03}Z",
        seconds_of_day / 3600,
        seconds_of_day % 3600 / 60,
        seconds_of_day % 60,
        since_epoch.subsec_millis()
    )
}

/// The year, month and day of the day `days` after 1970-01-01, by Howard
/// Hinnant's `civil_from_days`.
fn civil_date(days: u64) -> (u64, u64, u64) {
    let shifted_days = days + 719_468;
    let era = shifted_days / 146_097;
    let day_of_era = shifted_days % 146_097;
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 { shifted_month + 3 } else { shifted_month - 9 };
    let year = year_of_era + era * 400 + u64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The only test that starts the log, which takes the place of the
    /// standard error until it finishes.
    #[test]
    fn a_line_written_to_the_standard_error_is_in_the_log_with_its_time_once_the_log_finishes() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let configuration_directory = ConfigurationDirectory::of_home(temporary_directory.path());
        LogFile::start_with_errors(&configuration_directory).unwrap();

        // Exercise
        // Not `eprintln!`, which the test harness captures before it reaches
        // the standard error.
        std::io::stderr().write_all(b"cyrano: a line for the log\n").unwrap();
        LogFile::finish();

        // Verify
        let log = std::fs::read_to_string(configuration_directory.log_file()).unwrap();
        let logged_line = log.lines().find(|line| line.ends_with("cyrano: a line for the log")).unwrap();
        assert_eq!(logged_line.len(), "2026-12-14 09:41:07.123Z cyrano: a line for the log".len());
    }

    #[test]
    fn a_time_is_written_as_its_utc_date_and_time_to_the_millisecond() {
        // Exercise
        let text = utc_time(UNIX_EPOCH + Duration::from_millis(1_797_241_267_123));

        // Verify
        assert_eq!(text, "2026-12-14 09:41:07.123Z");
    }

    #[test]
    fn the_last_day_of_a_leap_february_is_the_twenty_ninth() {
        // Exercise
        let text = utc_time(UNIX_EPOCH + Duration::from_secs(1_709_164_800));

        // Verify
        assert_eq!(text, "2024-02-29 00:00:00.000Z");
    }
}
