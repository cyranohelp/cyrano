use std::backtrace::Backtrace;
use std::panic::PanicHookInfo;

use crate::diagnostics::log_file::LogFile;

/// Writes every panic to the log at once, with its thread and backtrace, in
/// place of the default message: a panic of a thread that the desktop app
/// cannot do without ends the process right after.
pub(crate) fn log_panics() {
    std::panic::set_hook(Box::new(|panic_hook_info: &PanicHookInfo| {
        let thread = std::thread::current();
        let thread_name = thread.name().unwrap_or("unnamed");
        let location =
            panic_hook_info.location().map_or_else(|| "an unknown place".to_string(), |location| location.to_string());
        let payload = panic_hook_info.payload();
        let message = payload
            .downcast_ref::<&str>()
            .map(ToString::to_string)
            .or_else(|| payload.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "no message".to_string());
        LogFile::write(&format!("cyrano: the thread {thread_name} panicked at {location}: {message}"));
        for backtrace_line in Backtrace::force_capture().to_string().lines() {
            LogFile::write(&format!("cyrano:     {backtrace_line}"));
        }
    }));
}
