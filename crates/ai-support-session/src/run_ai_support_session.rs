use std::sync::mpsc::{Receiver, TryRecvError};
use std::thread;
use std::time::Duration;

use crate::{AiSupportSession, Command, Phase, PublishedState};

/// How often `AiSupportSession` polls its requirements. Fast enough to see a quick
/// click by polling the pointer.
const TICK_INTERVAL: Duration = Duration::from_millis(15);

/// Drives `ai_support_session` until the command sender is dropped: handles every
/// command, advances it, and publishes each new state. An `AiSupportSession` received
/// from `replacements`, as made from a configuration that the settings window
/// changed, takes its place once no AI support session runs, so that none is cut short,
/// as while the update offer shows, which the replacement shows again.
pub fn run_ai_support_session(
    mut ai_support_session: AiSupportSession,
    replacements: Receiver<AiSupportSession>,
    commands: Receiver<Command>,
    published_state: PublishedState,
) {
    let mut last_published_state = ai_support_session.state();
    published_state.publish(last_published_state.clone());
    let mut waiting_replacement = None;
    loop {
        loop {
            match commands.try_recv() {
                Ok(command) => ai_support_session.handle(command),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return,
            }
        }
        // Only the latest replacement matters; none may ever come.
        if let Some(replacement) = replacements.try_iter().last() {
            waiting_replacement = Some(replacement);
        }
        if matches!(last_published_state.phase, Phase::Idle | Phase::UpdateOffer)
            && let Some(mut replacement) = waiting_replacement.take()
        {
            replacement.take_over_from(&ai_support_session);
            ai_support_session = replacement;
        }
        ai_support_session.advance();
        let state = ai_support_session.state();
        if state != last_published_state {
            published_state.publish(state.clone());
            last_published_state = state;
        }
        thread::sleep(TICK_INTERVAL);
    }
}
