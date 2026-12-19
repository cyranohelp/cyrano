use std::collections::VecDeque;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use cyrano_ai_support_session::Command;

/// The AI support session takes every command within one advance, a few
/// milliseconds, while its thread runs: a command it has not taken after this
/// long means that its thread is stuck.
const STUCK_AFTER: Duration = Duration::from_secs(5);

/// The command on its way to the AI support session.
struct CommandOnItsWay {
    command_name: &'static str,
    since: Instant,
    /// Whether the log has said that it is stuck.
    stuck_logged: bool,
}

/// The channel of the commands to the AI support session, which logs them:
/// each by name, and a command that the AI support session has not taken
/// after `STUCK_AFTER`, and when it takes it. The commands sent pass to the
/// returned receiver through a channel without a buffer, which hands each
/// over only once the AI support session takes it. It logs neither what a
/// command carries, which may be what the user said, nor where the panel is,
/// which changes at every frame of its moves.
pub(crate) fn logged_command_channel() -> Result<(Sender<Command>, Receiver<Command>), String> {
    let (session_commands, session_command_receiver) = mpsc::sync_channel::<Command>(0);
    let (command_sender, commands) = mpsc::channel::<Command>();
    let command_on_its_way: Arc<Mutex<Option<CommandOnItsWay>>> = Arc::new(Mutex::new(None));
    let watched_command_on_its_way = Arc::clone(&command_on_its_way);
    let describe = |error: std::io::Error| format!("the log of the commands: {error}");
    thread::Builder::new()
        .name("command-log".to_string())
        .spawn(move || {
            let mut waiting_commands = VecDeque::new();
            loop {
                if waiting_commands.is_empty() {
                    let Ok(command) = commands.recv() else {
                        return;
                    };
                    wait_with(&mut waiting_commands, command);
                }
                for command in commands.try_iter() {
                    wait_with(&mut waiting_commands, command);
                }
                let Some(command) = waiting_commands.pop_front() else {
                    continue;
                };
                let command_name = command_name(&command);
                *command_on_its_way.lock().unwrap_or_else(PoisonError::into_inner) =
                    Some(CommandOnItsWay { command_name, since: Instant::now(), stuck_logged: false });
                let session_ended = session_commands.send(command).is_err();
                if let Some(taken_command) = command_on_its_way.lock().unwrap_or_else(PoisonError::into_inner).take()
                    && taken_command.stuck_logged
                {
                    eprintln!(
                        "cyrano: the AI support session took {} after {:.1} s",
                        taken_command.command_name,
                        taken_command.since.elapsed().as_secs_f32()
                    );
                }
                if session_ended {
                    eprintln!("cyrano: the AI support session has ended, and takes no more commands");
                    return;
                }
            }
        })
        .map_err(describe)?;
    thread::Builder::new()
        .name("command-watchdog".to_string())
        .spawn(move || {
            loop {
                thread::sleep(Duration::from_secs(1));
                let mut command_on_its_way = watched_command_on_its_way.lock().unwrap_or_else(PoisonError::into_inner);
                if let Some(stuck_command) = command_on_its_way.as_mut()
                    && !stuck_command.stuck_logged
                    && stuck_command.since.elapsed() >= STUCK_AFTER
                {
                    eprintln!(
                        "cyrano: the AI support session has not taken {} for {} s: its thread is busy or stuck",
                        stuck_command.command_name,
                        STUCK_AFTER.as_secs()
                    );
                    stuck_command.stuck_logged = true;
                }
            }
        })
        .map_err(describe)?;
    Ok((command_sender, session_command_receiver))
}

/// Logs `command`, and puts it at the end of `waiting_commands`. The channel
/// hands over one command at each advance of the AI support session, and the
/// panel's area goes out at every frame of the panel's moves, faster than
/// that on a display above 60 Hz: only the latest area waits, so that the
/// user's commands are not held up behind the others.
fn wait_with(waiting_commands: &mut VecDeque<Command>, command: Command) {
    if matches!(command, Command::SetPanelArea(_)) {
        waiting_commands.retain(|waiting_command| !matches!(waiting_command, Command::SetPanelArea(_)));
    } else {
        eprintln!("cyrano: command: {}", command_name(&command));
    }
    waiting_commands.push_back(command);
}

fn command_name(command: &Command) -> &'static str {
    match command {
        Command::StartAiSupportSession => "StartAiSupportSession",
        Command::FinishSpeaking => "FinishSpeaking",
        Command::Cancel => "Cancel",
        Command::Retry => "Retry",
        Command::Repeat => "Repeat",
        Command::Next => "Next",
        Command::AcceptSuggestedAction { .. } => "AcceptSuggestedAction",
        Command::ShowIndicationPage { .. } => "ShowIndicationPage",
        Command::ClickDuringLook => "ClickDuringLook",
        Command::Close => "Close",
        Command::SetPanelArea(_) => "SetPanelArea",
        Command::EndRemoteSupportSession => "EndRemoteSupportSession",
        Command::SetMicrophoneOn(_) => "SetMicrophoneOn",
        Command::AnswerHelperCall => "AnswerHelperCall",
        Command::DeclineHelperCall => "DeclineHelperCall",
        Command::InstallUpdate => "InstallUpdate",
        Command::PostponeUpdate => "PostponeUpdate",
    }
}

#[cfg(test)]
mod tests {
    use cyrano_ai_support_session::PixelRect;

    use super::*;

    #[test]
    fn a_new_panel_area_takes_the_place_of_the_one_that_waits_behind_other_commands() {
        // Setup SUT
        let mut waiting_commands = VecDeque::new();
        wait_with(
            &mut waiting_commands,
            Command::SetPanelArea(PixelRect { x: 0.0, y: 0.0, width: 10.0, height: 10.0 }),
        );
        wait_with(&mut waiting_commands, Command::Next);

        // Exercise
        wait_with(
            &mut waiting_commands,
            Command::SetPanelArea(PixelRect { x: 5.0, y: 0.0, width: 10.0, height: 10.0 }),
        );

        // Verify
        assert_eq!(
            Vec::from(waiting_commands),
            vec![Command::Next, Command::SetPanelArea(PixelRect { x: 5.0, y: 0.0, width: 10.0, height: 10.0 })]
        );
    }
}
