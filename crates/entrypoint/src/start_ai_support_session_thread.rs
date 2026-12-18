use std::sync::mpsc::Receiver;
use std::thread;

use cyrano_ai_support_session::{AiSupportSession, Command, PublishedState, run_ai_support_session};

use crate::desktop_app_arguments::RESTARTED_ARGUMENT;
use crate::diagnostics::log_file::LogFile;
use crate::relaunch::relaunch;

/// Runs `ai_support_session` on a thread of its own, as `run_ai_support_session`
/// does, and starts the desktop app again if that thread ends by a panic, which
/// the log holds: without it, the desktop app would still show its tray icon,
/// and do nothing when asked for help.
pub(crate) fn start_ai_support_session_thread(
    ai_support_session: AiSupportSession,
    ai_support_sessions: Receiver<AiSupportSession>,
    commands: Receiver<Command>,
    published_state: PublishedState,
) -> Result<(), String> {
    let ai_support_session_thread = thread::Builder::new()
        .name("ai-support-session".to_string())
        .spawn(move || run_ai_support_session(ai_support_session, ai_support_sessions, commands, published_state))
        .map_err(|error| format!("the AI support session's thread: {error}"))?;
    thread::Builder::new()
        .name("ai-support-session-watch".to_string())
        .spawn(move || {
            if ai_support_session_thread.join().is_ok() {
                return;
            }
            eprintln!("cyrano: the AI support session's thread panicked: Cyrano starts again");
            // The new desktop app waits for this one to end.
            if let Err(message) = relaunch(&[RESTARTED_ARGUMENT]) {
                eprintln!("cyrano: {message}");
            }
            LogFile::finish();
            std::process::exit(1);
        })
        .map(|_watch_thread| ())
        .map_err(|error| format!("the watch of the AI support session's thread: {error}"))
}
